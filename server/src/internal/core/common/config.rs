use std::sync::Arc;

pub struct Config {
    pub environment: String,
}

impl Config {
    pub fn new() -> Arc<Self> {
        dotenvy::dotenv().ok();
        Arc::new(Self {
            environment: std::env::var("ENVIMONMENT").unwrap_or("LOCAL".to_string()),
        })
    }
}
