use super::wire::{self, Operation};
use super::*;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
enum Variant {
    Mint,
    Shifted,
    Since,
    ExtendedArgs,
    CompatibleData,
    WrongIndex,
    WrongSince,
    WrongOutpoint,
    WrongId,
    WrongDigest,
    WrongRecipient,
    MissingAction,
    WrongOperation,
    NoContent,
    NoMedia,
    BadMedia,
    ClusterWithoutDep,
    ClusterV1,
    ClusterV2,
    ClusterV2Extra,
    ClusterInvalid,
    RequiresExtension,
    WrongClusterCode,
    WrongClusterId,
    OwnerAbsent,
    OwnerInputOnly,
    OwnerOutputOnly,
    AgentOwns,
    AgentOverrides,
    AgentOtherId,
    MissingBoundary,
    Multipart,
    MultipartWrong,
    MultipartQuoted,
    MultipartTwo,
    Charset,
    ImmortalMint,
    Burn,
    BurnSuffix,
    BurnWrongId,
    BurnWrongAddress,
    BurnWrongOperation,
    BurnWithoutMessage,
    ImmortalBurn,
    MortalBurn,
    LastFalse,
    LastTrue,
    BadParameter,
    BurnBadMedia,
    BurnCluster,
}

fn execute(elf: &[u8], variant: Variant, burning: bool, expected: bool, native: bool, translated: bool) -> Value {
    use Variant::*;
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let sender = ctx.build_script(&aux, vec![1; 20].into()).unwrap();
    let other = ctx.build_script(&aux, vec![2; 20].into()).unwrap();
    let cluster = matches!(
        variant,
        ClusterV1
            | ClusterV2
            | ClusterV2Extra
            | ClusterInvalid
            | RequiresExtension
            | WrongClusterCode
            | WrongClusterId
            | OwnerAbsent
            | OwnerInputOnly
            | OwnerOutputOnly
            | AgentOwns
            | AgentOverrides
            | AgentOtherId
    );
    let recipient = if cluster && !matches!(variant, OwnerInputOnly | OwnerOutputOnly) { sender.clone() } else { other.clone() };
    let previous = packed::OutPoint::new_builder().tx_hash([0x55; 32].pack()).index(37u32).build();
    let since = if matches!(variant, Since | WrongSince) { 42u64 } else { 0u64 };
    let input = packed::CellInput::new_builder().previous_output(previous.clone()).since(since).build();
    let index = u64::from(matches!(variant, Shifted | WrongIndex));
    let mut preimage = input.as_slice().to_vec();
    if variant == WrongSince {
        preimage[0] ^= 1;
    }
    if variant == WrongOutpoint {
        preimage[40] ^= 1;
    }
    preimage.extend(if variant == WrongIndex { 0u64 } else { index }.to_le_bytes());
    let mut id = cellscript::ckb_blake2b256(&preimage);
    let mut args = id.to_vec();
    if matches!(variant, ExtendedArgs | BurnSuffix) {
        args.extend([7, 8, 9]);
    }
    let ty = ctx.build_script(&code, args.into()).unwrap();
    let mime: &[u8] = match variant {
        Multipart => b"multipart/mixed;boundary=Spore",
        MultipartWrong => b"multipart/mixed;boundary=Other",
        MultipartQuoted => b"multipart/mixed;boundary=\"Spore\"",
        MultipartTwo => b"multipart/mixed;boundary=Spore;boundary=Other",
        MissingBoundary => b"multipart/mixed",
        NoMedia => b"",
        BadMedia | BurnBadMedia => b"text",
        Charset => b"text/plain; charset=utf-8",
        ImmortalMint | ImmortalBurn => b"image/png;immortal=true",
        MortalBurn => b"image/png; immortal=false",
        LastFalse => b"image/png;immortal=true;immortal=false",
        LastTrue => b"image/png;immortal=false;immortal=true",
        BadParameter => b"text/plain;flag",
        _ => b"text/plain",
    };
    let content: &[u8] = if variant == NoContent { b"" } else { b"Permission to create is bound to the first input." };
    let content: &[u8] = if matches!(variant, Multipart | MultipartWrong | MultipartQuoted | MultipartTwo) {
        b"header\n--Spore\nbody"
    } else {
        content
    };
    let mut data = wire::spore_data(mime, content);
    if cluster || matches!(variant, ClusterWithoutDep | BurnCluster) {
        data = wire::table(&[wire::bytes(mime), wire::bytes(content), wire::bytes(&[0x66; 32])]);
    }
    if variant == CompatibleData {
        data = wire::table(&[wire::bytes(mime), wire::bytes(content), vec![], vec![11, 22], vec![]]);
    }
    let cell = |lock: packed::Script, typed: bool, cap: u64| {
        packed::CellOutput::new_builder().lock(lock).type_(typed.then(|| ty.clone()).pack()).capacity(cap * 100_000_000).build()
    };
    let payload = Bytes::copy_from_slice(&data);
    ctx.create_cell_with_out_point(
        previous,
        cell(sender.clone(), burning, 1000),
        if burning { payload.clone() } else { Bytes::new() },
    );
    let mut builder = TransactionBuilder::default().input(input);
    if cluster {
        let mut dependency = |program: &str, authority: &packed::Script, args: u8, body: Vec<u8>| {
            let path = if translated { format!("target/artifacts/{program}.elf") } else { format!(".deps/spore/build/release/{program}") };
            let binary = std::fs::read(path).unwrap();
            let script = packed::Script::new_builder()
                .code_hash(packed::CellOutput::calc_data_hash(&Bytes::from(binary)))
                .hash_type(ckb_testtool::ckb_types::core::ScriptHashType::Data1)
                .args(Bytes::from(vec![args; 32]).pack())
                .build();
            let output = packed::CellOutput::new_builder()
                .capacity(100_000_000_000u64)
                .type_(Some(script).pack())
                .lock(authority.clone())
                .build();
            let point = ctx.create_cell(output, body.into());
            packed::CellDep::new_builder().out_point(point).build()
        };
        let owner = if matches!(variant, OwnerAbsent | OwnerOutputOnly | AgentOwns) { &other } else { &sender };
        let mut fields = vec![wire::bytes(b"Cluster"), wire::bytes(b"Research")];
        if variant != ClusterV1 {
            fields.push(if variant == RequiresExtension { wire::bytes(&[0x22; 32]) } else { vec![] });
        }
        if variant == ClusterV2Extra {
            fields.push(vec![0x55]);
        }
        let mut payload = wire::table(&fields);
        if variant == ClusterInvalid {
            payload[0] ^= 1;
        }
        builder = builder.cell_dep(dependency(
            if variant == WrongClusterCode { "cluster_proxy" } else { "cluster" },
            owner,
            if variant == WrongClusterId { 0x67 } else { 0x66 },
            payload,
        ));
        if matches!(variant, AgentOwns | AgentOverrides | AgentOtherId) {
            builder = builder.cell_dep(dependency(
                "cluster_agent",
                if variant == AgentOwns { &sender } else { &other },
                if variant == AgentOtherId { 0x67 } else { 0x66 },
                vec![0x33; 32],
            ));
        }
    }
    if index == 1 {
        builder = builder.output(cell(sender.clone(), false, 200)).output_data(Bytes::new().pack());
    }
    builder = builder
        .output(cell(recipient.clone(), !burning, 1000 - 200 * index))
        .output_data(if burning { Bytes::new() } else { payload }.pack());
    if matches!(variant, WrongId | BurnWrongId) {
        id[31] ^= 1;
    }
    let mut digest = cellscript::ckb_blake2b256(&data);
    if variant == WrongDigest {
        digest[31] ^= 1;
    }
    let op = if matches!(variant, WrongOperation | BurnWrongOperation) {
        Operation::Transfer { from: sender.as_slice(), to: recipient.as_slice() }
    } else if burning {
        Operation::Burn { from: if variant == BurnWrongAddress { recipient.as_slice() } else { sender.as_slice() } }
    } else {
        Operation::Mint { to: if variant == WrongRecipient { sender.as_slice() } else { recipient.as_slice() }, digest: &digest }
    };
    if !matches!(variant, MissingAction | BurnWithoutMessage) {
        let target = ty.calc_script_hash();
        let message = if native {
            if index == 1 {
                builder = builder.witness(Bytes::new().pack());
            }
            wire::input_type(&wire::native(target.as_slice(), &id, op, cellscript::ckb_blake2b256))
        } else {
            wire::envelope(target.as_slice(), &wire::action(&id, op))
        };
        builder = builder.witness(Bytes::from(message).pack());
    }
    let tx = ctx.complete_tx(builder.build());
    let mut result = observe(&ctx, &tx, &ty, ScriptGroupType::Type, elf, expected);
    result["witnesses_sha256"] = json!(hex::encode(Sha256::digest(tx.data().witnesses().as_slice())));
    result["type_args"] = json!(hex::encode(ty.args().raw_data()));
    result["data_hash"] = json!(hex::encode(cellscript::ckb_blake2b256(&data)));
    result
}

#[test]
fn paired_creation_and_destruction() {
    use Variant::*;
    let upstream = std::fs::read("target/upstream.elf").unwrap();
    let compiled = std::fs::read("target/artifacts/spore.elf").unwrap();
    let mut rows = vec![];
    let native = std::fs::read("target/artifacts/native.elf").unwrap();
    let mut native_rows = vec![];
    let creation = &[
        (Mint, 0),
        (Shifted, 0),
        (Since, 0),
        (ExtendedArgs, 0),
        (CompatibleData, 0),
        (WrongIndex, 63),
        (WrongSince, 63),
        (WrongOutpoint, 63),
        (WrongId, 12),
        (WrongDigest, 12),
        (WrongRecipient, 13),
        (MissingAction, 8),
        (WrongOperation, 11),
        (NoContent, 66),
        (NoMedia, 64),
        (BadMedia, 80),
        (ClusterWithoutDep, 6),
        (ClusterV1, 0),
        (ClusterV2, 0),
        (ClusterV2Extra, 0),
        (ClusterInvalid, 5),
        (RequiresExtension, 73),
        (WrongClusterCode, 6),
        (WrongClusterId, 6),
        (OwnerAbsent, 7),
        (OwnerInputOnly, 7),
        (OwnerOutputOnly, 7),
        (AgentOwns, 0),
        (AgentOverrides, 7),
        (AgentOtherId, 0),
        (MissingBoundary, 64),
        (Multipart, 0),
        (MultipartWrong, 69),
        (MultipartQuoted, 69),
        (MultipartTwo, 0),
        (Charset, 0),
        (ImmortalMint, 0),
    ][..];
    let destruction = &[
        (Burn, 0),
        (BurnSuffix, 0),
        (BurnWrongId, 12),
        (BurnWrongAddress, 13),
        (BurnWrongOperation, 11),
        (BurnWithoutMessage, 8),
        (ImmortalBurn, 65),
        (MortalBurn, 0),
        (LastFalse, 0),
        (LastTrue, 65),
        (BadParameter, 83),
        (BurnBadMedia, 80),
        (BurnCluster, 0),
    ][..];
    for (burning, cases) in [(false, creation), (true, destruction)] {
        for &(variant, exit) in cases {
            eprintln!("{variant:?}");
            let a = execute(&upstream, variant, burning, exit == 0, false, false);
            assert_eq!(a["exit"], exit);
            let b = execute(&compiled, variant, burning, exit == 0, false, true);
            assert_eq!(b["exit"], exit, "{variant:?}");
            for key in ["tx_bytes", "type_args", "data_hash"] {
                assert_eq!(a[key], b[key]);
            }
            let c = execute(&native, variant, burning, exit == 0, true, true);
            for key in ["type_args", "data_hash"] {
                assert_eq!(a[key], c[key]);
            }
            native_rows.push(json!({"phase": if burning {"burn"} else {"mint"},"case":variant,"upstream":a,"native":c}));
            rows.push(json!({"phase":if burning {"burn"} else {"mint"},"case":variant,"upstream":a,"cellscript":b}));
        }
    }
    std::fs::write("target/lifecycle.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let frozen = std::fs::read_to_string("docs/lifecycle.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&frozen).unwrap(), json!(rows));
    native_report("lifecycle", native_rows, 50);
}

pub(super) fn rerun(elf: &[u8], row: &Value) -> Value {
    let variant = serde_json::from_value(row["case"].clone()).unwrap();
    execute(elf, variant, row["phase"] == "burn", row["upstream"]["exit"] == 0, true, true)
}
