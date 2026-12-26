use crate::{
    db::{
        DbPool,
        models::{NewUser, OnboardingTokenHash, PasswordHash},
        schema::{onboarding_tokens, users},
    },
    errors::{AuthError, Result},
};

use diesel::prelude::*;
use diesel_async::{AsyncConnection, RunQueryDsl};

pub async fn onboard(
    pool: &DbPool,
    onboarding_token: String,
    username: String,
    password: String,
) -> Result<(i32, String)> {
    let onboarding_token = OnboardingTokenHash::hash(onboarding_token);

    // scoped to avoid holding conn when password hashing runs
    {
        let mut conn = pool.get().await?;
        if !diesel::select(diesel::dsl::exists(
            onboarding_tokens::table.find(&onboarding_token),
        ))
        .get_result(&mut conn)
        .await?
        {
            Err(AuthError::InvalidOnboardingToken)?;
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
            Err(AuthError::InvalidOnboardingToken)?;
        }
        Ok(diesel::insert_into(users::table)
            .values(&NewUser {
                username: &username,
                password_hash: &password_hash,
            })
            .on_conflict_do_nothing()
            .returning((users::id, users::username))
            .get_result::<(i32, String)>(conn)
            .await
            .optional()?
            .ok_or(AuthError::UsernameTaken)?)
    })
    .await
}
