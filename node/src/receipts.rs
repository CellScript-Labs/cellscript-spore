use super::*;
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};

const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";

// Rebuild the digest from the raw witnesses, without using the signing helper.
fn verify_signature(body: &Value, owner: &Value) -> Result<()> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(body.clone())?;
    let tx: packed::Transaction = rpc.into();
    ensure!(tx.raw().inputs().len() == 1 && tx.witnesses().len() == 2);
    let args = packed::WitnessArgs::from_slice(&tx.witnesses().get(0).unwrap().raw_data())?;
    let signature = args.lock().to_opt().context("signature missing")?.raw_data();
    ensure!(signature.len() == 65 && args.as_slice() == witness(&signature));
    let sig = RecoverableSignature::from_compact(&signature[..64], RecoveryId::try_from(i32::from(signature[64]))?)?;
    let mut bytes = tx.calc_tx_hash().as_slice().to_vec();
    for i in 0..tx.witnesses().len() {
        let mut data = tx.witnesses().get(i).unwrap().raw_data().to_vec();
        if i == 0 {
            let start = data.len() - 65;
            data[start..].fill(0);
        }
        bytes.extend((data.len() as u64).to_le_bytes());
        bytes.extend(data);
    }
    let public = Secp256k1::new().recover_ecdsa(&Message::from_digest(ckb_hash(&bytes)), &sig)?;
    ensure!(*owner == json!({"code_hash":SECP,"hash_type":"data","args":hex0x(&ckb_hash(&public.serialize())[..20])}));
    Ok(())
}

#[test]
fn replay_signed_lifecycles() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let evidence: Value = serde_json::from_str(include_str!("../../docs/signed.json"))?;
    ensure!(evidence["revision"] == include_str!("../ckb.rev").trim());
    for (name, file, codes) in [
        ("original", "target/upstream.elf", [63, 12, 61, 13, 12]),
        ("cellscript", "target/artifacts/spore.elf", [5, 5, 5, 5, 38]),
    ] {
        let run = &evidence[name];
        let elf = fs::read(root.join(file))?;
        ensure!(run["elf"] == file && run["sha256"] == sha256_hex(&elf) && run["data_hash"] == ckb_hash_hex(&elf));
        for step in ["deployment", "minted", "transferred", "burned"] {
            let mut body = run[step]["tx"].clone();
            if step == "deployment" {
                ensure!(body["outputs_data"][0].is_null());
                body["outputs_data"][0] = json!(hex0x(&elf));
            }
            let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(body)?;
            let packed: packed::Transaction = rpc.into();
            ensure!(run[step]["tx_hash"] == hex0x(packed.calc_tx_hash().as_slice()));
            ensure!(run[step]["status"]["status"] == "committed");
        }
        let deployment = &run["deployment"];
        let deployed = committed_transaction_hash(deployment)?;
        let owner = &deployment["tx"]["outputs"][1]["lock"];
        let buyer = &run["transferred"]["tx"]["outputs"][0]["lock"];
        ensure!(owner != buyer);
        let a = script(owner)?;
        let b = script(buyer)?;
        let prev = out_point(deployed, 1);
        let input = packed::CellInput::from(serde_json::from_value::<ckb_jsonrpc_types::CellInput>(
            json!({"previous_output":prev,"since":"0x0"}),
        )?);
        let id = ckb_hash(&[input.as_slice(), &1u64.to_le_bytes()].concat());
        let ty = json!({"code_hash":run["data_hash"],"hash_type":"data2","args":hex0x(&id)});
        let selector = script(&ty)?.calc_script_hash();
        let payload = wire::spore_data(b"text/plain;charset=utf-8", b"Spore on an isolated integration chain");
        let digest = ckb_hash(&payload);
        let minted = &run["minted"]["tx"];
        let transferred = &run["transferred"]["tx"];
        let burned = &run["burned"]["tx"];
        ensure!(minted["outputs"][1] == typed(owner, &ty) && minted["outputs_data"] == json!(["0x", hex0x(&payload)]));
        ensure!(transferred["outputs"] == json!([typed(buyer, &ty)]) && transferred["outputs_data"] == json!([hex0x(&payload)]));
        ensure!(burned["outputs"] == json!([output(AMOUNT, buyer)]) && burned["outputs_data"] == json!(["0x"]));
        for (tx, source, index, op) in [
            (minted, deployment, 1, Operation::Mint { to: a.as_slice(), digest: &digest }),
            (transferred, &run["minted"], 1, Operation::Transfer { from: a.as_slice(), to: b.as_slice() }),
            (burned, &run["transferred"], 0, Operation::Burn { from: b.as_slice() }),
        ] {
            let lock = &source["tx"]["outputs"][index]["lock"];
            ensure!(
                tx["inputs"][0]
                    == json!({"previous_output":out_point(committed_transaction_hash(source)?,index as u64),"since":"0x0"})
            );
            ensure!(
                tx["cell_deps"] == minted["cell_deps"]
                    && tx["cell_deps"][0] == json!({"out_point":out_point(deployed,0),"dep_type":"code"})
            );
            ensure!(tx["cell_deps"][1]["dep_type"] == "dep_group");
            let mut envelope = wire::envelope(selector.as_slice(), &wire::action(&id, op));
            ensure!(tx["witnesses"][1] == hex0x(&envelope));
            verify_signature(tx, lock)?;
            let mut altered = tx.clone();
            envelope[52] ^= 1;
            altered["witnesses"][1] = json!(hex0x(&envelope));
            ensure!(verify_signature(&altered, lock).is_err());
        }
        for (key, exit) in [
            "index",
            "digest",
            "mutation",
            "recipient",
            "burn_id",
            "unsigned_mint",
            "unsigned_transfer",
            "unsigned_burn",
            "changed_witness",
        ]
        .into_iter()
        .zip(codes.into_iter().chain([-2, -2, -2, -31]))
        {
            let entry = &run["checks"][key];
            let (hash, source) = match key {
                "index" | "digest" => (&run["data_hash"], "Outputs[1].Type"),
                "mutation" | "recipient" | "burn_id" => (&run["data_hash"], "Inputs[0].Type"),
                _ => (&json!(SECP), "Inputs[0].Lock"),
            };
            ensure!(entry["expected"] == json!({"source":source,"data_hash":hash,"error_code":exit}));
            ensure!(entry["matched_expected"] == true && entry["status"] == "rejected");
            let reason = entry["reason"].as_str().context("missing error")?;
            ensure!(
                reason.contains(source)
                    && reason.contains(&format!("error code {exit} "))
                    && reason.contains(&hash.as_str().unwrap()[2..])
            );
        }
        ensure!(run["checks"]["resigned"]["cycles"].is_string());
    }
    Ok(())
}
