use serenity::{client::ClientBuilder, model::id::GuildId, prelude::*};
use std::{collections::HashMap, fs};

use boty_rs::{
    bot::framework::build_framework,
    cli::root::Root,
    config::toml_config::{TomlConfig, load_config},
    data::{history::load_history, server_client::ServerClient},
    llm::gemini::gemini_client::GeminiClient,
    tts::edge_tts::edge_tts_client::EdgeTTSClient,
};
use clap::Parser;
use tracing::error;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("CryptoProvider's install failed");
    let root = Root::parse();
    let content = fs::read_to_string(&root.config_path)?;
    let config: TomlConfig = load_config(&content)?;
    // Config Tokens
    let dc_token = config.keys.discord_token;
    let llm_token = config.keys.llm_token;
    let tavily_token = config.keys.tavily_token;
    // Guilds registereds
    let server_clients: RwLock<HashMap<GuildId, ServerClient>> = RwLock::new(load_history());
    // Reqwest client
    let client = reqwest::Client::new();
    // LLM client
    let gemini_client = GeminiClient::new(llm_token, tavily_token, client);
    // Voice client
    let edge_client = EdgeTTSClient::new("es-PE-AlexNeural").await?;
    // Serenity config
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let mut client = ClientBuilder::new(dc_token, intents)
        .framework(build_framework(
            Box::new(gemini_client),
            Box::new(edge_client),
            server_clients,
        ))
        .await
        .expect("Err creating client");
    if let Err(why) = client.start().await {
        error!("Client error: {why:?}");
    }
    Ok(())
}
