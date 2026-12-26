use crate::{
    db::{DbPool, functions::lower, models::PasswordHash, schema::users},
    errors::{AuthError, Result},
};

use diesel::prelude::*;
use diesel_async::RunQueryDsl;

pub async fn login(pool: &DbPool, username: String, password: String) -> Result<(i32, String)> {
    // scoped to avoid holding conn when password hashing runs
    let (id, username, password_hash) = {
        let mut conn = pool.get().await?;
        users::table
            .select((users::id, users::username, users::password_hash))
            .filter(lower(users::username).eq(username.to_lowercase()))
            .first::<(i32, String, PasswordHash)>(&mut conn)
            .await
            .optional()?
            .ok_or(AuthError::InvalidCredentials)?
    };

    password_hash.verify(password).await?;

    Ok((id, username))
}
