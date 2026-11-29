use serenity::model::gateway::Ready;
use tracing::info;

pub async fn ready(data_about_bot: &Ready) {
    info!("Connected as {}", data_about_bot.user.name);
}
