use poise::{CreateReply, command};
use serenity::{builder::CreateAttachment, model::user::User};
use tracing::error;

use crate::bot::framework::{Context, get_message_history, record_message};

#[command(slash_command)]
pub async fn hola(
    ctx: Context<'_>,
    #[description = "Hola"] user: Option<User>,
) -> anyhow::Result<()> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let guild_id = ctx.guild_id();
    let response = format!("Hola {}", u.name);
    ctx.say(response.clone()).await?;
    record_message(ctx.framework(), guild_id, response, String::from("boty")).await;
    Ok(())
}

#[command(slash_command)]
pub async fn sorry(ctx: Context<'_>) -> anyhow::Result<()> {
    let guild_id = ctx.guild_id();
    let response = format!("Perdón fuí un bot malo, me perdonas {}?", ctx.author().name);
    ctx.say(response.clone()).await?;
    record_message(ctx.framework(), guild_id, response, String::from("boty")).await;
    Ok(())
}
#[command(slash_command)]
pub async fn hablar(
    ctx: Context<'_>,
    #[description = "Escribe el mensaje que quieras preguntarle"] prompt: String,
) -> anyhow::Result<()> {
    ctx.say(format!("**{}**: {}", ctx.author().name, prompt,))
        .await?;
    ctx.defer().await?;
    let guild_id = ctx.guild_id();
    let llm_provider = ctx.data().llm.as_ref();
    let tts_provider = ctx.data().tts.as_ref();
    record_message(
        ctx.framework(),
        guild_id,
        prompt.clone(),
        ctx.author().name.clone(),
    )
    .await;
    let full_prompt = get_message_history(ctx.framework(), guild_id).await;
    let response: String = match llm_provider.generate(&full_prompt).await {
        Ok(text) => text,
        Err(err) => {
            error!("{:#}", err);
            ctx.say("Ocurrió un error bro programame bien.").await?;
            return Ok(());
        }
    };
    record_message(
        ctx.framework(),
        guild_id,
        response.clone(),
        String::from("boty"),
    )
    .await;
    let audio_bytes = tts_provider.generate(&response).await?;
    let file = CreateAttachment::bytes(audio_bytes, "respuesta.mp3");
    ctx.send(CreateReply::default().attachment(file)).await?;
    Ok(())
}
