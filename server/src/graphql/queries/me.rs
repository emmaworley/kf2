use crate::db::Pool;
use crate::db::schema::users;
use crate::errors::Result;

use diesel::prelude::*;
use diesel_async::RunQueryDsl;

pub async fn me(pool: &Pool, id: i32) -> Result<String> {
    let mut conn = pool.get().await?;

    Ok(users::table
        .select(users::username)
        .find(id)
        .get_result(&mut conn)
        .await?)
}
