use serenity::async_trait;

#[async_trait]
pub trait VoiceProvider: Send + Sync {
    async fn generate(&self, prompt: &str) -> anyhow::Result<Vec<u8>>;
}
