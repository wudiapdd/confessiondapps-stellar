#![cfg(test)]

use super::*;
use soroban_sdk::{Env, String, symbol_short};

#[test]
fn test_campus_whisper_flow() {
    let env = Env::default();

    let contract_id = env.register_contract(None, CampusWhisperContract);
    let client = CampusWhisperContractClient::new(&env, &contract_id);

    // Wall should be empty initially
    assert_eq!(client.fetch_all_secrets().len(), 0);

    // Broadcast a secret
    let msg = String::from_str(&env, "Secret message from the quad.");
    let tag = symbol_short!("RANT");
    let post_id = client.broadcast_secret(&msg, &tag);

    let all_secrets = client.fetch_all_secrets();
    assert_eq!(all_secrets.len(), 1);
    
    let secret = all_secrets.get(0).unwrap();
    assert_eq!(secret.content, msg);
    assert_eq!(secret.tag, tag);
    assert_eq!(secret.post_id, post_id);

    // Erase the secret
    let success = client.erase_secret(&post_id);
    assert!(success);
    assert_eq!(client.fetch_all_secrets().len(), 0);
}
