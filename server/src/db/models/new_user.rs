use crate::db::{models::PasswordHash, schema::users};

use diesel::prelude::*;

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser<'a> {
    pub username: &'a str,
    pub password_hash: &'a PasswordHash,
}
