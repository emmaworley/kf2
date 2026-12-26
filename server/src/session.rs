use anyhow::anyhow;
use async_trait::async_trait;

use axum_session::SessionNullPool;
use axum_session_auth::{AuthSession, Authentication};
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

use crate::db::{DbPool, schema::users};

#[derive(Debug, Clone)]
pub struct User {
    pub id: i32,
}

pub type Auth = AuthSession<User, i32, SessionNullPool, DbPool>;

#[async_trait]
impl Authentication<User, i32, DbPool> for User {
    async fn load_user(user_id: i32, pool: Option<&DbPool>) -> anyhow::Result<Self> {
        let pool = pool.ok_or(anyhow!("db pool missing"))?;
        let mut conn = pool.get().await?;

        let id = users::table
            .select(users::id)
            .find(user_id)
            .first::<i32>(&mut conn)
            .await?;

        Ok(Self { id })
    }

    fn is_authenticated(&self) -> bool {
        true
    }

    fn is_active(&self) -> bool {
        true
    }

    fn is_anonymous(&self) -> bool {
        false
    }
}
