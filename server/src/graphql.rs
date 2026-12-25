use crate::Result;
use crate::db::models::{NewUser, PasswordHash};
use crate::db::schema::{onboarding_tokens, users};
use crate::db::{DbPool, models::OnboardingTokenHash};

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
    async fn hello(&self) -> &str {
        "hello world!"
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
        conn.transaction(async |conn| {
            if diesel::delete(onboarding_tokens::table.find(&onboarding_token))
                .execute(conn)
                .await?
                == 0
            {
                return Err("onboarding token not found".into());
            }
            Ok(diesel::insert_into(users::table)
                .values(&NewUser {
                    username: &username,
                    password_hash: &password_hash,
                })
                .returning(users::username)
                .get_result::<String>(conn)
                .await?)
        })
        .await
    }

    async fn login(&self, ctx: &Context<'_>, username: String, password: String) -> Result<String> {
        // todo: actually create a session on success
        let pool = ctx.data::<DbPool>().map_err(|e| e.message)?;

        // use closure to mask error reason
        // todo: properly mask record not found / invalid password
        async || -> Result<String> {
            let (username, password_hash) = {
                // scoped to avoid holding conn when password hashing runs
                let mut conn = pool.get().await?;
                users::table
                    .select((users::username, users::password_hash))
                    .filter(lower(users::username).eq(username.to_lowercase()))
                    .first::<(String, PasswordHash)>(&mut conn)
                    .await?
            };
            password_hash.verify(password).await?;
            Ok(username)
        }().await.map_err(|_| "login failed".into())
    }
}

pub type Kf2Schema = Schema<Query, Mutation, EmptySubscription>;

pub fn schema_builder() -> SchemaBuilder<Query, Mutation, EmptySubscription> {
    Schema::build(Query, Mutation, EmptySubscription)
}
