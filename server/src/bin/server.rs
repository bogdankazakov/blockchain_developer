use server::internal::adapters::common::config;
use server::internal::adapters::handlers::rest_server;
use server::internal::adapters::repositories::contracts::voting_contract::VotingContract;
use server::internal::core::services::voting_service::VotingService;
use server::internal::core::value_objects::address;
use server::internal::core::value_objects::blockchain::Blockchain;
use std::sync::Arc;
use tracing_subscriber::filter;
use tracing_subscriber::Layer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

//
#[tokio::main]
async fn main() {
    // Basic

    let adapters_config = config::Config::new();

    let stdout_log = tracing_subscriber::fmt::layer().with_target(false).pretty();

    tracing_subscriber::registry()
        .with(stdout_log.with_filter(filter::LevelFilter::INFO))
        .init();

    // Repos

    let voting_contract = VotingContract::new(
        adapters_config.rpc_url.clone(),
        address::Address::new(
            adapters_config.voting_contract_address.clone(),
            Blockchain::ETHEREUM.to_string(),
        ),
        adapters_config.backend_private_key.clone(),
    )
    .await
    .unwrap();

    // Services

    let voting_srv = VotingService::new(voting_contract);

    // Handlers

    let server = rest_server::RestServer::new(Arc::new(voting_srv));

    // Run

    Arc::new(server).run().await.unwrap();
}
