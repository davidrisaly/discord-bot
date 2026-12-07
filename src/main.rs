mod commands;
mod counting;
mod database;
mod tests;

use database::Store;
use poise::{
    Framework, FrameworkOptions,
    serenity_prelude::{ClientBuilder, GatewayIntents},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let token = std::env::var("DISCORD_TOKEN")?;
    let intents = GatewayIntents::non_privileged()
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::MESSAGE_CONTENT;

    let framework_opt = FrameworkOptions {
        commands: commands::import(),
        event_handler: |ctx, event| Box::pin(commands::handle(ctx, event)),
        ..Default::default()
    };
    let framework = Framework::builder()
        .options(framework_opt)
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(commands::U {
                    db: Store::new("hihu.db").await?,
                })
            })
        })
        .build();

    println!(
        "{} v{} ({})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("COMMIT"),
    );
    let mut client = ClientBuilder::new(token, intents)
        .framework(framework)
        .await?;
    client.start().await?;

    Ok(())
}
