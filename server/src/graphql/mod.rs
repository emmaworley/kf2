mod mutations;
mod queries;

use crate::db::DbPool;
use crate::errors::Kf2Error;
use crate::session::{Auth, User};

use async_graphql::{Context, EmptySubscription, Object, Schema, SchemaBuilder};

impl From<Kf2Error> for async_graphql::Error {
    fn from(err: Kf2Error) -> Self {
        match err {
            Kf2Error::Auth(err) => Self::new(err.to_string()),
            _ => Self::new("Internal server error"),
        }
    }
}

pub struct Query;

#[Object]
impl Query {
    async fn me(&self, ctx: &Context<'_>) -> async_graphql::Result<Option<String>> {
        let auth = ctx.data::<Auth>()?;
        let pool = ctx.data::<DbPool>()?;

        Ok(match auth.current_user {
            Some(User { id }) => Some(queries::me(pool, id).await?),
            None => None,
        })
    }
}

pub struct Mutation;

#[Object]
impl Mutation {
    async fn login(
        &self,
        ctx: &Context<'_>,
        username: String,
        password: String,
    ) -> async_graphql::Result<String> {
        let auth = ctx.data::<Auth>()?;
        let pool = ctx.data::<DbPool>()?;

        let (id, username) = mutations::login(pool, username, password).await?;
        auth.login_user(id);

        Ok(username)
    }

    async fn logout(&self, ctx: &Context<'_>) -> async_graphql::Result<bool> {
        let auth = ctx.data::<Auth>()?;

        auth.logout_user();

        Ok(true)
    }

    async fn onboard(
        &self,
        ctx: &Context<'_>,
        onboarding_token: String,
        username: String,
        password: String,
    ) -> async_graphql::Result<String> {
        let auth = ctx.data::<Auth>()?;
        let pool = ctx.data::<DbPool>()?;

        let (id, username) = mutations::onboard(pool, onboarding_token, username, password).await?;
        auth.login_user(id);

        Ok(username)
    }
}

pub type Kf2Schema = Schema<Query, Mutation, EmptySubscription>;

pub fn schema_builder() -> SchemaBuilder<Query, Mutation, EmptySubscription> {
    Schema::build(Query, Mutation, EmptySubscription)
}
