use anyhow::Ok;
use msedge_tts::{
    tts::{SpeechConfig, client::tokio_runtime::connect_async},
    voice::tokio_runtime::get_voices_list_async,
};
use serenity::async_trait;

use crate::tts::voice_provider::VoiceProvider;

pub struct EdgeTTSClient {
    pub config: SpeechConfig,
}
impl EdgeTTSClient {
    pub async fn new(name: &str) -> anyhow::Result<Self> {
        let voices = get_voices_list_async().await?;
        let voice = voices.iter().find(|voice| {
            voice
                .short_name
                .as_deref()
                .is_some_and(|short_name| short_name.contains(name))
        });
        let Some(voice) = voice else {
            anyhow::bail!("Error getting voice config");
        };
        let config = SpeechConfig::from(voice);
        Ok(Self { config })
    }
}
#[async_trait]
impl VoiceProvider for EdgeTTSClient {
    async fn generate(&self, prompt: &str) -> anyhow::Result<Vec<u8>> {
        let mut tts_client = connect_async().await?;
        let audio = tts_client.synthesize(prompt, &self.config).await?;
        Ok(audio.audio_bytes)
    }
}
