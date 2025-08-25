use std::sync::Arc;

pub struct Config {
    pub backend_private_key: String,
    pub voting_contract_address: String,
    pub rpc_url: String,
}

impl Config {
    pub fn new() -> Arc<Self> {
        dotenvy::dotenv().ok();
        Arc::new(Self {
            backend_private_key: std::env::var("DEPLOYER_PRIVATE_KEY").unwrap(),
            voting_contract_address: std::env::var("VOTING_CONTRACT_ADDRESS").unwrap(),
            rpc_url: std::env::var("RPC_URL").unwrap(),
        })
    }
}
