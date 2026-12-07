//! for checking if counting goes right

use crate::{commands::FrameworkContext, database::Store};
use anyhow::Result;
use serenity::{
    all::prelude::CacheHttp,
    model::{channel::Message, id::GuildId},
};

#[allow(unused)]
pub async fn counting(ctx: FrameworkContext<'_>, message: &Message) -> Result<()> {
    let db = &ctx.user_data.db;
    let cache_http = &ctx.serenity_context.http();
    let guild_id = message.guild_id.expect("Can't retrieve guild's id");

    let current_number = db.get_current_number(guild_id).await?;
    let current_author = db.get_current_author(guild_id).await?;

    let message_u64 = message.content.parse::<u64>()?;
    let warn_same_author = &format!(
        "<@{}>, you're already done this!\nCounter resets to {}.",
        message.author.id, 1
    );
    let warn_wrong_num = &format!(
        "Wrong number! <@{}>, The next number is {}.\nCounter resets to {}.",
        message.author.id, current_number, 1
    );

    if message_u64 == current_number && message.author.id != current_author {
        success(db, message).await?;
        message.react(&ctx.serenity_context.http(), '✅').await?;
    } else if message_u64 != current_number {
        reset(db, guild_id).await?;
        message.channel_id.say(cache_http, warn_wrong_num).await?;
    } else if message.author.id == current_author {
        reset(db, guild_id).await?;
        message.channel_id.say(cache_http, warn_same_author).await?;
    }

    Ok(())
}

async fn success(db: &Store, message: &Message) -> Result<()> {
    let guild_id = message.guild_id.expect("Can't retrieve guild's id");
    let current_number = db.get_current_number(guild_id).await?;

    db.set_current_number(current_number + 1, guild_id).await?;
    db.set_current_author(message.author.id.into(), guild_id)
        .await?;
    Ok(())
}

async fn reset(db: &Store, guild_id: GuildId) -> Result<()> {
    db.set_current_number(1, guild_id).await?;
    db.set_current_author(1, guild_id).await?;
    Ok(())
}
