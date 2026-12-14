use super::*;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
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
    InvalidBefore,
    InvalidAfter,
    TruncatedHeader,
    BadFinalAction,
    EmptyAlongside,
    WrongScriptAlongside,
    InvalidOnly,
    CompatExtraColumns,
    MutatedExtraColumn,
    ArgsSuffix,
    Charset,
    Immortal,
    UnquotedWhitespace,
    MissingEquals,
    Quoted,
    QuoteOpen,
}

use super::wire::{self, bytes, table, word};

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
enum Entry {
    CoBuild,
    Native,
    BadTag,
    Short,
    Trailing,
    Reserved,
    Unknown,
    Misplaced,
}

fn message(ty: &packed::Script, sender: &packed::Script, receiver: &packed::Script, change: Variation, entry: Entry) -> Vec<u8> {
    use Variation::*;
    if change == NoMessage {
        return vec![];
    }
    let mut id = ty.args().raw_data()[..32].to_vec();
    if change == WrongId {
        id[0] ^= 1;
    }
    let from = if change == WrongSender { receiver } else { sender };
    let to = if change == WrongReceiver { sender } else { receiver };
    let operation = wire::Operation::Transfer { from: from.as_slice(), to: to.as_slice() };
    let mut script_hash = ty.calc_script_hash().as_slice().to_vec();
    if change == OtherScript {
        script_hash[0] ^= 1;
    }
    if entry != Entry::CoBuild {
        let mut payload = wire::native(&script_hash, &id, operation, cellscript::ckb_blake2b256);
        match entry {
            Entry::BadTag => payload[0] ^= 1,
            Entry::Short => {
                payload.pop();
            }
            Entry::Trailing => payload.push(0),
            Entry::Reserved => *payload.last_mut().unwrap() = 1,
            Entry::Unknown => payload[40] = 3,
            _ => {}
        }
        return wire::input_type(&payload);
    }
    let body = wire::action(&id, operation);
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

fn execute(elf: &[u8], change: Variation, len: usize, expected: bool, entry: Entry) -> Value {
    use Variation::*;
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let sender = ctx.build_script(&aux, vec![0xa5; 20].into()).unwrap();
    let receiver = ctx.build_script(&aux, vec![0x45; if change == LongAddress { 177 } else { 20 }].into()).unwrap();
    let ty = ctx.build_script(&code, vec![0x42; if change == ArgsSuffix { 37 } else { 32 }].into()).unwrap();
    let mime: &[u8] = match change {
        Charset => b"text/plain;charset=utf-8",
        Immortal => b"text/plain;immortal=true",
        UnquotedWhitespace => b"  application/json; version=1  ; x=2  ",
        MissingEquals => b"text/plain;flag",
        Quoted => b"text/plain; title=\"example title\"",
        QuoteOpen => b"text/plain; title=\"example",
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
    if matches!(change, CompatExtraColumns | MutatedExtraColumn) {
        data = table(&[bytes(mime), bytes(&vec![0x6b; len]), vec![], vec![0xaa], vec![1, 2]]);
    }
    if change == BadData {
        data[4] += 1;
    }
    let mut after = data.clone();
    if matches!(change, Mutated | ChangedCluster | MutatedExtraColumn) {
        *after.last_mut().unwrap() ^= 1;
    }
    let witness = message(&ty, &sender, &receiver, change, entry);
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
    if change == SecondWitness || entry == Entry::Misplaced {
        builder = builder.witness(Bytes::from_static(b"other").pack());
    }
    let invalid = message(&ty, &sender, &receiver, BadTable, Entry::CoBuild);
    let mut trailing = message(&ty, &sender, &receiver, ExtraActionAfter, Entry::CoBuild);
    // The second entry's Bytes length must agree with its table boundary.
    let trailing_len = trailing.len();
    let payload_bytes = wire::action(&[0; 32], wire::Operation::Transfer { from: sender.as_slice(), to: receiver.as_slice() }).len();
    trailing[trailing_len - payload_bytes - 4] ^= 1;
    let empty = [word(0xff000001), table(&[bytes(&[]), table(&[word(4)])])].concat();
    let witnesses = match change {
        InvalidBefore => vec![invalid, witness],
        InvalidAfter => vec![witness, invalid],
        TruncatedHeader => vec![word(0xff000001), witness],
        BadFinalAction => vec![trailing, witness],
        EmptyAlongside => vec![empty, witness],
        WrongScriptAlongside => vec![witness, message(&ty, &sender, &receiver, OtherScript, Entry::CoBuild)],
        InvalidOnly => vec![invalid, trailing],
        ExtraMessage => vec![witness.clone(), witness],
        _ => vec![witness],
    };
    for w in witnesses {
        builder = builder.witness(Bytes::from(w).pack());
    }
    let tx = ctx.complete_tx(builder.build());
    let mut observation = observe(&ctx, &tx, &ty, ScriptGroupType::Type, elf, expected);
    observation["witnesses_sha256"] = json!(hex::encode(Sha256::digest(tx.data().witnesses().as_slice())));
    observation
}

#[test]
fn paired_plain_transfer() {
    use Variation::*;
    let reference = std::fs::read("target/upstream.elf").expect("run ./scripts/reference.sh");
    let compiled = std::fs::read("target/artifacts/spore.elf").expect("run cargo run --locked");
    let translated = cellscript::strip_vm_abi_trailer(&compiled);
    let mut rows = vec![];
    let native = std::fs::read("target/artifacts/native.elf").unwrap();
    let mut native_rows = vec![];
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
        (InvalidBefore, 300, 0),
        (InvalidAfter, 300, 0),
        (TruncatedHeader, 300, 0),
        (BadFinalAction, 300, 0),
        (EmptyAlongside, 300, 8),
        (WrongScriptAlongside, 300, 8),
        (InvalidOnly, 300, 8),
        (CompatExtraColumns, 300, 0),
        (MutatedExtraColumn, 300, 61),
        (ArgsSuffix, 300, 0),
        (Charset, 300, 0),
        (Immortal, 300, 0),
        (UnquotedWhitespace, 300, 0),
        (MissingEquals, 300, 83),
        (Quoted, 300, 0),
        (QuoteOpen, 300, 84),
    ] {
        eprintln!("{variation:?} {length}");
        let a = execute(&reference, variation, length, rust_exit == 0, Entry::CoBuild);
        assert_eq!(a["exit"], rust_exit);
        let b = execute(translated, variation, length, rust_exit == 0, Entry::CoBuild);
        assert_eq!(b["exit"], rust_exit, "{variation:?}");
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        if !matches!(
            variation,
            DuplicateAction
                | ReorderedFields
                | WrongUnion
                | BadTable
                | ExtraMessage
                | ExtraAction
                | ExtraActionAfter
                | NonemptySeal
                | SecondWitness
                | InvalidBefore
                | InvalidAfter
                | TruncatedHeader
                | BadFinalAction
                | EmptyAlongside
                | WrongScriptAlongside
                | InvalidOnly
        ) {
            let c = execute(&native, variation, length, rust_exit == 0, Entry::Native);
            native_rows.push(json!({"variation":variation,"content_bytes":length,"upstream":a,"native":c}));
        }
        rows.push(json!({"variation":variation,"content_bytes":length,"upstream":a,"cellscript":b}));
    }
    std::fs::write("target/transfers.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let frozen = std::fs::read_to_string("docs/transfers.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&frozen).unwrap(), json!(rows));
    native_report("transfers", native_rows, 37);
}

#[test]
fn native_format_rejections() {
    use Entry::*;
    let native = std::fs::read("target/artifacts/native.elf").unwrap();
    let rows = [BadTag, Short, Trailing, Reserved, Unknown, Misplaced]
        .into_iter()
        .map(|entry| {
            eprintln!("{entry:?}");
            let c = execute(&native, Variation::Ordinary, 300, false, entry);
            json!({"entry":entry,"native":c})
        })
        .collect();
    native_report("transport", rows, 6);
}

pub(super) fn rerun(elf: &[u8], row: &Value) -> Value {
    if let Some(entry) = row.get("entry") {
        return execute(elf, Variation::Ordinary, 300, false, serde_json::from_value(entry.clone()).unwrap());
    }
    let variant = serde_json::from_value(row["variation"].clone()).unwrap();
    execute(elf, variant, row["content_bytes"].as_u64().unwrap() as usize, row["upstream"]["exit"] == 0, Entry::Native)
}
