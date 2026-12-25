use crate::db::{DbPool, sql_types::OnboardingToken};
use crate::Result;

use async_graphql::{Context, EmptySubscription, Object, Schema, SchemaBuilder};
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

pub struct Query;

#[Object]
impl Query {
    async fn hello(&self) -> &str {
        "hello world!"
    }

    async fn username_by_onboarding_token(
        &self,
        ctx: &Context<'_>,
        onboarding_token: String,
    ) -> Result<String> {
        use crate::schema::users::dsl;

        let pool = ctx.data::<DbPool>().map_err(|e| e.message)?;
        let mut conn = pool.get().await?;

        let username = dsl::users
            .filter(dsl::onboarding_token.eq(OnboardingToken::new(onboarding_token))) // todo: this should be the hash of the token
            .select(dsl::username)
            .first::<String>(&mut conn)
            .await?;

        Ok(username)
    }
}

pub struct Mutation;

#[Object]
impl Mutation {
    async fn onboard(&self, _onboarding_token: String, _password: String) -> bool {
        true
    }
}

pub type Kf2Schema = Schema<Query, Mutation, EmptySubscription>;

pub fn schema_builder() -> SchemaBuilder<Query, Mutation, EmptySubscription> {
    Schema::build(Query, Mutation, EmptySubscription)
}
