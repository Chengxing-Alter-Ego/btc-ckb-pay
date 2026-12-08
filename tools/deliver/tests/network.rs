use pay_deliver::Profile;
use serde_json::json;
#[test]
fn d59_network_pairs_are_independent_and_fail_closed() {
    let mut pairs = std::collections::HashSet::new();
    for raw in [
        include_str!("../../../deployments/testnet.json"),
        include_str!("../../../deployments/testnet4.json"),
        include_str!("../../../deployments/mainnet.json"),
    ] {
        let p: Profile = serde_json::from_str(raw).unwrap();
        assert!(pairs.insert((p.ckb_genesis.clone(), p.bitcoin_genesis.clone())));
        assert!(p.check_pair(&p.ckb_genesis, &p.bitcoin_genesis).is_ok());
        assert!(p
            .check_pair(&format!("0x{}", "ab".repeat(32)), &p.bitcoin_genesis)
            .is_err());
        assert!(p.check_pair(&p.ckb_genesis, &"cd".repeat(32)).is_err());
        assert!(p.deployment.is_none());
        assert!(p.previous.is_empty());
    }
}
#[test]
fn d66_d71_reject_unknown_lock_or_stale_spv_and_allow_registered_history() {
    use ckb_types::{packed::Script, prelude::*};
    let mut root: serde_json::Value =
        serde_json::from_str(include_str!("../../../deployments/testnet.json")).unwrap();
    let h = format!("0x{}", "08".repeat(32));
    let instance = Script::default();
    let hash = format!("0x{}", hex::encode(instance.calc_script_hash().as_slice()));
    let code = json!({"codeHash":h,"hashType":"data2","cellDep":{"out_point":{"tx_hash":h,"index":"0x0"},"dep_type":"code"}});
    let d = json!({"version":0,"order":code,"spv":{"typeHash":hash,"script":ckb_jsonrpc_types::Script::from(instance),"proofRpc":"http://localhost:1234"}});
    root["previous"] = json!([d]);
    let p: Profile = serde_json::from_value(root).unwrap();
    let correct = Script::new_builder()
        .code_hash([8; 32].pack())
        .hash_type(4u8)
        .build();
    let id = ckb_types::packed::Script::default()
        .calc_script_hash()
        .unpack();
    assert!(p.resolve(&correct, &id).is_ok());
    assert!(p.resolve(&correct, &[0; 32]).is_err());
    assert!(p
        .resolve(&correct.as_builder().hash_type(1u8).build(), &id)
        .is_err());
}
