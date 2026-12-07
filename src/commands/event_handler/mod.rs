use super::FrameworkContext;
use crate::{counting::counting, database::Channel};

use anyhow::Result;
use poise::serenity_prelude::FullEvent;
use serenity::model::{
    channel::Message,
    gateway::Ready,
    guild::{Guild, Member},
    id::{ChannelId, GuildId},
    user::User,
};

fn ready(data_about_bot: &Ready) {
    if let Some(discriminator) = data_about_bot.user.discriminator {
        println!("{}#{} is online", data_about_bot.user.name, discriminator);
    } else {
        println!("{} is online", data_about_bot.user.name)
    }
}

async fn guild_create(ctx: FrameworkContext<'_>, guild: &Guild) -> Result<()> {
    let guild_id = guild.id;
    let db = &ctx.user_data.db;
    let get_channel_id_by_name = |name: &str| {
        guild
            .channels
            .values()
            .find(|c| c.name == name)
            .map(|c| c.id)
            .unwrap_or_else(|| panic!("Channel {name} not existed"))
    };

    if !db.is_exist(guild_id).await? {
        println!(
            "Configuration for guild {} not existed, initilizing...",
            guild.name
        );
        db.init(guild_id).await?;

        println!("Watching for channels...");
        for channel in [Channel::Welcome, Channel::Goodbye, Channel::Counting] {
            let channel_name = channel.get_name();
            let channel_id = get_channel_id_by_name(channel.get_name());
            println!("Found {} ({})", channel_name, channel_id);
            db.set_channel_id(&channel, guild_id, channel_id).await?;
        }
        println!("Channels assigned to guild configuration");
    }

    Ok(())
}

async fn guild_member_addition(ctx: FrameworkContext<'_>, new_member: &Member) -> Result<()> {
    let db = &ctx.user_data.db;
    let http_cache = &ctx.serenity_context.http;
    let channel_id = db
        .get_channel_id(Channel::Welcome, new_member.guild_id)
        .await?;
    let msg = db
        .get_welcome_message(channel_id)
        .await?
        .replace("{mention}", &format!("<@{}>", new_member.user.id));
    ChannelId::new(channel_id).say(http_cache, msg).await?;
    new_member
        .add_role(&ctx.serenity_context.http, 1566272833246732328)
        .await?;
    Ok(())
}

async fn guild_member_removal(
    ctx: FrameworkContext<'_>,
    guild_id: &GuildId,
    user: &User,
) -> Result<()> {
    let db = &ctx.user_data.db;
    let http_cache = &ctx.serenity_context.http;
    let channel_id = db.get_channel_id(Channel::Welcome, *guild_id).await?;
    let msg = db
        .get_goodbye_message(guild_id.get())
        .await?
        .replace("{mention}", &format!("<@{}>", user.id));

    ChannelId::new(channel_id).say(http_cache, msg).await?;
    Ok(())
}

async fn message(ctx: FrameworkContext<'_>, new_message: &Message) -> Result<()> {
    let guild_id = new_message.guild_id.expect("Can't retrieve guild's id");
    let counting_channel_id = &ctx
        .user_data
        .db
        .get_channel_id(Channel::Counting, guild_id)
        .await?;
    if new_message.channel_id == *counting_channel_id {
        counting(ctx, new_message).await?;
    }

    Ok(())
}

pub async fn event_handler(ctx: FrameworkContext<'_>, event: &FullEvent) -> Result<()> {
    match event {
        FullEvent::Ready { data_about_bot } => ready(data_about_bot),
        FullEvent::GuildCreate { guild, .. } => guild_create(ctx, guild).await?,
        FullEvent::GuildMemberAddition { new_member } => {
            guild_member_addition(ctx, new_member).await?
        }
        FullEvent::GuildMemberRemoval { guild_id, user, .. } => {
            guild_member_removal(ctx, guild_id, user).await?
        }
        FullEvent::Message { new_message } => message(ctx, new_message).await?,
        _ => {}
    }

    Ok(())
}
