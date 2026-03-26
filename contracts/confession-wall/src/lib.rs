#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug)]
pub struct SecretPost {
    pub post_id: u64,
    pub content: String,
    pub tag: Symbol,
    pub timestamp: u64,
}

const SECRET_STORAGE: Symbol = symbol_short!("whisper");

#[contract]
pub struct CampusWhisperContract;

#[contractimpl]
impl CampusWhisperContract {
    /// Broadcast a new anonymous secret to the campus wall.
    pub fn broadcast_secret(env: Env, content: String, tag: Symbol) -> u64 {
        let mut secrets: Vec<SecretPost> = env.storage().instance().get(&SECRET_STORAGE).unwrap_or(Vec::new(&env));
        let post_id = env.prng().gen::<u64>();
        let timestamp = env.ledger().timestamp();

        let new_secret = SecretPost {
            post_id,
            content,
            tag,
            timestamp,
        };

        secrets.push_back(new_secret);
        env.storage().instance().set(&SECRET_STORAGE, &secrets);
        post_id
    }

    /// Retrieve all secrets broadcasted to the wall.
    pub fn fetch_all_secrets(env: Env) -> Vec<SecretPost> {
        env.storage().instance().get(&SECRET_STORAGE).unwrap_or(Vec::new(&env))
    }

    /// Erase a specific secret from the blockchain by its ID.
    pub fn erase_secret(env: Env, post_id: u64) -> bool {
        let mut secrets: Vec<SecretPost> = env.storage().instance().get(&SECRET_STORAGE).unwrap_or(Vec::new(&env));

        for i in 0..secrets.len() {
            if let Some(post) = secrets.get(i) {
                if post.post_id == post_id {
                    secrets.remove(i);
                    env.storage().instance().set(&SECRET_STORAGE, &secrets);
                    return true;
                }
            }
        }
        false
    }
}

mod test;