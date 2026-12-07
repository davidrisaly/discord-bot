mod event_handler;

use crate::database::Store;
use anyhow::{Error as E, Result};
use poise::{Command, serenity_prelude::FullEvent};

pub type Context<'a> = poise::Context<'a, U, E>;
pub type FrameworkContext<'a> = poise::FrameworkContext<'a, U, E>;
pub struct U {
    pub db: Store,
}

pub async fn handle(ctx: FrameworkContext<'_>, event: &FullEvent) -> Result<()> {
    event_handler::event_handler(ctx, event).await?;
    Ok(())
}

#[poise::command(slash_command)]
pub async fn ping(ctx: Context<'_>) -> Result<()> {
    ctx.say("pong").await?;
    Ok(())
}

#[poise::command(slash_command)]
pub async fn welcome(ctx: Context<'_>, message: String) -> Result<()> {
    ctx.data()
        .db
        .set_welcome_message(&message, ctx.guild_id().unwrap())
        .await?;
    ctx.say(format!("`welcome.message` set to {message}"))
        .await?;
    Ok(())
}

#[poise::command(slash_command)]
pub async fn goodbye(ctx: Context<'_>, message: String) -> Result<()> {
    ctx.data()
        .db
        .set_goodbye_message(&message, ctx.guild_id().unwrap())
        .await?;
    ctx.say(format!("`welcome.message` set to {message}"))
        .await?;
    Ok(())
}

pub fn import() -> Vec<Command<U, E>> {
    vec![ping(), welcome(), goodbye()]
}
