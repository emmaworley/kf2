use crate::Result;
use crate::db::models::{NewUser, PasswordHash};
use crate::db::schema::{onboarding_tokens, users};
use crate::db::{DbPool, models::OnboardingTokenHash};
use crate::session::{Auth, User};

use anyhow::anyhow;
use async_graphql::{Context, EmptySubscription, Object, Schema, SchemaBuilder};
use diesel::prelude::*;
use diesel::sql_types::Text;
use diesel_async::{AsyncConnection, RunQueryDsl};

#[declare_sql_function]
extern "SQL" {
    fn lower(x: Text) -> Text;
}

pub struct Query;

#[Object]
impl Query {
    async fn me(&self, ctx: &Context<'_>) -> Result<Option<String>> {
        let auth = ctx.data::<Auth>().map_err(|e| e.message)?;
        let pool = ctx.data::<DbPool>().map_err(|e| e.message)?;

        let mut conn = pool.get().await?;

        Ok(match auth.current_user {
            Some(User { id }) => Some(
                users::table
                    .select(users::username)
                    .find(id)
                    .get_result(&mut conn)
                    .await?,
            ),
            None => None,
        })
    }
}

pub struct Mutation;

#[Object]
impl Mutation {
    async fn onboard(
        &self,
        ctx: &Context<'_>,
        onboarding_token: String,
        username: String,
        password: String,
    ) -> Result<String> {
        let auth = ctx.data::<Auth>().map_err(|e| e.message)?;
        let pool = ctx.data::<DbPool>().map_err(|e| e.message)?;

        let onboarding_token = OnboardingTokenHash::hash(onboarding_token);

        {
            // scoped to avoid holding conn when password hashing runs
            let mut conn = pool.get().await?;
            if !diesel::select(diesel::dsl::exists(
                onboarding_tokens::table.find(&onboarding_token),
            ))
            .get_result(&mut conn)
            .await?
            {
                return Err("onboarding token not found".into());
            }
        }

        let password_hash = PasswordHash::hash(password).await?;

        let mut conn = pool.get().await?;
        let (id, username) = conn
            .transaction(async |conn| {
                if diesel::delete(onboarding_tokens::table.find(&onboarding_token))
                    .execute(conn)
                    .await?
                    == 0
                {
                    return Err(anyhow!("onboarding token not found"));
                }
                Ok(diesel::insert_into(users::table)
                    .values(&NewUser {
                        username: &username,
                        password_hash: &password_hash,
                    })
                    .returning((users::id, users::username))
                    .get_result::<(i32, String)>(conn)
                    .await?)
            })
            .await?;

        auth.login_user(id);
        Ok(username)
    }

    async fn login(&self, ctx: &Context<'_>, username: String, password: String) -> Result<String> {
        let auth = ctx.data::<Auth>().map_err(|e| e.message)?;
        let pool = ctx.data::<DbPool>().map_err(|e| e.message)?;

        // use closure to mask error reason
        // todo: properly mask record not found / invalid password
        async || -> Result<String> {
            let (id, username, password_hash) = {
                // scoped to avoid holding conn when password hashing runs
                let mut conn = pool.get().await?;
                users::table
                    .select((users::id, users::username, users::password_hash))
                    .filter(lower(users::username).eq(username.to_lowercase()))
                    .first::<(i32, String, PasswordHash)>(&mut conn)
                    .await?
            };

            password_hash.verify(password).await?;

            auth.login_user(id);
            Ok(username)
        }()
        .await
        .map_err(|_| "login failed".into())
    }

    async fn logout(&self, ctx: &Context<'_>) -> Result<bool> {
        let auth = ctx.data::<Auth>().map_err(|e| e.message)?;

        auth.logout_user();

        Ok(true)
    }
}

pub type Kf2Schema = Schema<Query, Mutation, EmptySubscription>;

pub fn schema_builder() -> SchemaBuilder<Query, Mutation, EmptySubscription> {
    Schema::build(Query, Mutation, EmptySubscription)
}
