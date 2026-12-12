use super::*;

#[derive(Clone, Copy, Debug, serde::Serialize, PartialEq)]
enum Variation {
    Ordinary,
    LongAddress,
    DuplicateInput,
    DuplicateOutput,
    Mutated,
    BadData,
    WrongId,
    WrongSender,
    WrongReceiver,
    OtherScript,
    DuplicateAction,
    NoMessage,
    ReorderedFields,
    WrongUnion,
    BadTable,
    ExtraMessage,
    ExtraAction,
    ExtraActionAfter,
    NonemptySeal,
    DifferentMime,
    Png,
    Json,
    Audio,
    Compound,
    Minimal,
    NoSeparator,
    BadMain,
    EmptySubtype,
    NonUtf8,
    BadExtension,
    Cluster,
    ChangedCluster,
    SecondWitness,
}

fn word(v: usize) -> Vec<u8> {
    u32::try_from(v).unwrap().to_le_bytes().to_vec()
}

fn table(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut pos = 4 * (fields.len() + 1);
    let mut offsets = vec![];
    for field in fields {
        offsets.extend(word(pos));
        pos += field.len();
    }
    [word(pos), offsets, fields.concat()].concat()
}

fn bytes(v: &[u8]) -> Vec<u8> {
    [word(v.len()), v.to_vec()].concat()
}

fn address(s: &packed::Script) -> Vec<u8> {
    [word(0), s.as_slice().to_vec()].concat()
}

fn message(ty: &packed::Script, sender: &packed::Script, receiver: &packed::Script, change: Variation) -> Vec<u8> {
    use Variation::*;
    if change == NoMessage {
        return vec![];
    }
    let mut id = ty.args().raw_data().to_vec();
    if change == WrongId {
        id[0] ^= 1;
    }
    let from = address(if change == WrongSender { receiver } else { sender });
    let to = address(if change == WrongReceiver { sender } else { receiver });
    let transfer = table(&[id, from, to]);
    let body = [word(1), transfer].concat();
    let mut script_hash = ty.calc_script_hash().as_slice().to_vec();
    if change == OtherScript {
        script_hash[0] ^= 1;
    }
    let action = table(&[vec![0; 32], script_hash, bytes(&body)]);
    let actions = match change {
        DuplicateAction => table(&[action.clone(), action]),
        ExtraAction => table(&[table(&[vec![0; 32], vec![7; 32], bytes(&body)]), action]),
        ExtraActionAfter => table(&[action, table(&[vec![0; 32], vec![7; 32], bytes(&body)])]),
        _ => table(&[action]),
    };
    let seal = if change == NonemptySeal { bytes(&[0x78; 65]) } else { bytes(&[]) };
    let msg = table(&[actions]);
    let layout = if change == ReorderedFields { table(&[msg, seal]) } else { table(&[seal, msg]) };
    let mut result = [word(0xff000001), layout].concat();
    if change == WrongUnion {
        result[0] = 2;
    }
    if change == BadTable {
        result[40] += 1;
    }
    result
}

fn execute(elf: &[u8], change: Variation, len: usize, expected: bool) -> Value {
    use Variation::*;
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let sender = ctx.build_script(&aux, vec![0xa5; 20].into()).unwrap();
    let receiver = ctx.build_script(&aux, vec![0x45; if change == LongAddress { 177 } else { 20 }].into()).unwrap();
    let ty = ctx.build_script(&code, vec![0x42; 32].into()).unwrap();
    let mime: &[u8] = match change {
        DifferentMime => b"image/jpeg",
        Png => b"image/png",
        Json => b"application/json",
        Audio => b"audio/ogg",
        Compound => b"application/vnd.test+json",
        Minimal => b"x/y",
        NoSeparator => b"textplain",
        BadMain => b"#foo/plain",
        EmptySubtype => b"text/",
        NonUtf8 => b"\xff/plain",
        BadExtension => b"text/plain;mutant[]=bad",
        _ => b"text/plain",
    };
    let cluster = if matches!(change, Cluster | ChangedCluster) { bytes(&[0x42; 32]) } else { vec![] };
    let mut data = table(&[bytes(mime), bytes(&vec![0x6b; len]), cluster]);
    if change == BadData {
        data[4] += 1;
    }
    let mut after = data.clone();
    if matches!(change, Mutated | ChangedCluster) {
        *after.last_mut().unwrap() ^= 1;
    }
    let witness = message(&ty, &sender, &receiver, change);
    let mut builder = TransactionBuilder::default();
    let cell = |lock: packed::Script| {
        packed::CellOutput::new_builder().lock(lock).type_(Some(ty.clone()).pack()).capacity(500_000_000_000u64).build()
    };
    for _ in 0..if change == DuplicateInput { 2 } else { 1 } {
        let prev = ctx.create_cell(cell(sender.clone()), Bytes::copy_from_slice(&data));
        builder = builder.input(packed::CellInput::new_builder().previous_output(prev).build());
    }
    for _ in 0..if change == DuplicateOutput { 2 } else { 1 } {
        builder = builder.output(cell(receiver.clone())).output_data(Bytes::copy_from_slice(&after).pack());
    }
    if change == SecondWitness {
        builder = builder.witness(Bytes::from_static(b"other").pack());
    }
    for _ in 0..if change == ExtraMessage { 2 } else { 1 } {
        builder = builder.witness(Bytes::copy_from_slice(&witness).pack());
    }
    let tx = ctx.complete_tx(builder.build());
    let mut observation = observe(&ctx, &tx, &ty, ScriptGroupType::Type, elf, expected);
    observation["witnesses_sha256"] = json!(hex::encode(Sha256::digest(tx.data().witnesses().as_slice())));
    observation
}

#[test]
fn paired_plain_transfer() {
    use Variation::*;
    let program = cellscript::compile_file_with_entry_action(
        "src/transfer.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "verify",
    )
    .unwrap();
    program.validate().unwrap();
    let record = program.verified_lowering_record.as_ref().unwrap();
    let calls = record
        .typed_semantics
        .entries
        .iter()
        .flat_map(|entry| &entry.blocks)
        .flat_map(|block| &block.operations)
        .filter_map(|operation| operation.call.as_ref());
    assert!(calls.clone().any(|call| call.target == "__ckb_cell_data_equal"));
    let reference = std::fs::read("target/upstream.elf").expect("run ./scripts/reference.sh");
    let translated = cellscript::strip_vm_abi_trailer(&program.artifact_bytes);
    let mut rows = vec![];
    for (variation, length, rust_exit) in [
        (Ordinary, 1, 0),
        (Ordinary, 300, 0),
        (Ordinary, 513, 0),
        (Ordinary, 4096, 0),
        (LongAddress, 300, 0),
        (DuplicateInput, 300, 68),
        (DuplicateOutput, 300, 67),
        (Mutated, 300, 61),
        (Mutated, 4096, 61),
        (BadData, 300, 62),
        (WrongId, 300, 12),
        (WrongSender, 300, 13),
        (WrongReceiver, 300, 13),
        (OtherScript, 300, 10),
        (DuplicateAction, 300, 10),
        (NoMessage, 300, 8),
        (WrongUnion, 300, 8),
        (ReorderedFields, 300, 8),
        (BadTable, 300, 8),
        (ExtraMessage, 300, 8),
        (ExtraAction, 300, 0),
        (ExtraActionAfter, 300, 0),
        (NonemptySeal, 300, 0),
        (Cluster, 300, 0),
        (ChangedCluster, 300, 61),
        (SecondWitness, 300, 0),
        (DifferentMime, 300, 0),
        (Png, 300, 0),
        (Json, 300, 0),
        (Audio, 300, 0),
        (Compound, 300, 0),
        (Minimal, 1, 0),
        (NoSeparator, 300, 80),
        (BadMain, 300, 81),
        (EmptySubtype, 300, 80),
        (NonUtf8, 300, 80),
        (BadExtension, 300, 85),
    ] {
        eprintln!("{variation:?} {length}");
        let a = execute(&reference, variation, length, rust_exit == 0);
        assert_eq!(a["exit"], rust_exit);
        let b = execute(translated, variation, length, rust_exit == 0);
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        rows.push(json!({"variation":variation,"content_bytes":length,"upstream":a,"cellscript":b}));
    }
    std::fs::write("target/transfers.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let frozen = std::fs::read_to_string("docs/transfers.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&frozen).unwrap(), json!(rows));
}
