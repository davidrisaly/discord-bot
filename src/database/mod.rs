use std::str::FromStr;

use serenity::model::id::{ChannelId, GuildId};
use sqlx::{Result, Row, SqlitePool, sqlite::SqliteConnectOptions};

pub enum Channel {
    Welcome,
    Goodbye,
    Counting,
}

impl Channel {
    pub fn get_name<'a>(&self) -> &'a str {
        match self {
            Self::Welcome => "welcome",
            Self::Goodbye => "goodbye",
            Self::Counting => "counting-test", // TODO rename counting-test ke counting klo udah production-ready
        }
    }
}

pub struct Store {
    pub pool: SqlitePool,
}
impl Store {
    pub async fn new(path: &str) -> Result<Self> {
        let option = SqliteConnectOptions::from_str(path)?.create_if_missing(true);
        let pool = SqlitePool::connect_with(option).await?;

        sqlx::query(include_str!("./schema.sqlite"))
            .execute(&pool)
            .await?;

        Ok(Self { pool })
    }

    pub async fn is_exist(&self, guild_id: GuildId) -> Result<bool> {
        let row = sqlx::query("SELECT guild_id FROM guild_cfg WHERE guild_id=$1")
            .bind(guild_id.get() as i64)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.is_some())
    }

    pub async fn init(&self, guild_id: GuildId) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query("INSERT INTO guild_cfg VALUES ($1)")
            .bind(guild_id.get() as i64)
            .execute(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO welcome (guild_id) VALUES ($1)")
            .bind(guild_id.get() as i64)
            .execute(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO goodbye (guild_id) VALUES ($1)")
            .bind(guild_id.get() as i64)
            .execute(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO counting (guild_id) VALUES ($1)")
            .bind(guild_id.get() as i64)
            .execute(&mut *tx)
            .await?;

        tx.commit().await
    }

    pub async fn set_channel_id(
        &self,
        channel: &Channel,
        guild_id: GuildId,
        id: ChannelId,
    ) -> Result<()> {
        let sql = match channel {
            Channel::Welcome => "UPDATE welcome SET channel_id=$1 WHERE guild_id=$2",
            Channel::Goodbye => "UPDATE goodbye SET channel_id=$1 WHERE guild_id=$2",
            Channel::Counting => "UPDATE counting SET channel_id=$1 WHERE guild_id=$2",
        };

        sqlx::query(sql)
            .bind(id.get() as i64)
            .bind(guild_id.get() as i64)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_channel_id(&self, channel: Channel, guild_id: GuildId) -> Result<u64> {
        let sql = match channel {
            Channel::Welcome => "SELECT channel_id FROM welcome WHERE guild_id=$1",
            Channel::Goodbye => "SELECT channel_id FROM goodbye WHERE guild_id=$1",
            Channel::Counting => "SELECT channel_id FROM counting WHERE guild_id=$1",
        };

        let res = sqlx::query(sql)
            .bind(guild_id.get() as i64)
            .fetch_one(&self.pool)
            .await?;
        Ok(res.get("channel_id"))
    }

    /*
     * Welcome/Goodbye
     */
    pub async fn get_welcome_message(&self, guild_id: u64) -> Result<String> {
        let res = sqlx::query("SELECT message FROM welcome WHERE guild_id=$1")
            .bind(guild_id as i64)
            .fetch_one(&self.pool)
            .await?;
        Ok(res.get("message"))
    }

    pub async fn set_welcome_message(&self, message: &String, guild_id: GuildId) -> Result<()> {
        sqlx::query("UPDATE welcome SET message=$1 WHERE guild_id=$2")
            .bind(message)
            .bind(guild_id.get() as i64)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_goodbye_message(&self, guild_id: u64) -> Result<String> {
        let res = sqlx::query("SELECT message FROM goodbye WHERE guild_id=$1")
            .bind(guild_id as i64)
            .fetch_one(&self.pool)
            .await?;
        Ok(res.get("message"))
    }

    pub async fn set_goodbye_message(&self, message: &String, guild_id: GuildId) -> Result<()> {
        sqlx::query("UPDATE goodbye SET message=$1 WHERE guild_id=$2")
            .bind(message)
            .bind(guild_id.get() as i64)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /*
     * Counting
     */
    pub async fn set_current_number(&self, current_number: u64, guild_id: GuildId) -> Result<()> {
        sqlx::query("UPDATE counting SET current_number=$1 WHERE guild_id=$2")
            .bind(current_number as i64)
            .bind(guild_id.get() as i64)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_current_number(&self, guild_id: GuildId) -> Result<u64> {
        let res = sqlx::query("SELECT current_number FROM counting WHERE guild_id=$1")
            .bind(guild_id.get() as i64)
            .fetch_one(&self.pool)
            .await?;
        Ok(res.get("current_number"))
    }

    pub async fn set_current_author(&self, current_author: u64, guild_id: GuildId) -> Result<()> {
        sqlx::query("UPDATE counting SET current_author=$1 WHERE guild_id=$2")
            .bind(current_author as i64)
            .bind(guild_id.get() as i64)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_current_author(&self, guild_id: GuildId) -> Result<u64> {
        let res = sqlx::query("SELECT current_author FROM counting WHERE guild_id=$1")
            .bind(guild_id.get() as i64)
            .fetch_one(&self.pool)
            .await?;
        Ok(res.get("current_author"))
    }
}
