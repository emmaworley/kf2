use std::io::Write;

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use diesel::deserialize::{FromSql, FromSqlRow};
use diesel::serialize::IsNull;
use diesel::{expression::AsExpression, pg::Pg, serialize::ToSql};

use crate::db::schema::sql_types::Kf2PasswordHash;
use crate::errors::{AuthError, Result};

#[derive(AsExpression, FromSqlRow)]
#[diesel(sql_type = Kf2PasswordHash)]
pub struct PasswordHash(argon2::PasswordHash);

impl PasswordHash {
    pub async fn hash(password: String) -> Result<Self> {
        tokio::task::spawn_blocking(move || {
            Ok(Self(Argon2::default().hash_password(password.as_bytes())?))
        })
        .await?
    }

    pub async fn verify(self, password: String) -> Result<()> {
        tokio::task::spawn_blocking(move || {
            match Argon2::default().verify_password(password.as_bytes(), &self.0) {
                Ok(_) => Ok(()),
                Err(argon2::password_hash::Error::PasswordInvalid) => {
                    Err(AuthError::InvalidCredentials.into())
                }
                Err(e) => Err(e.into()),
            }
        })
        .await?
    }
}

impl std::fmt::Debug for PasswordHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PasswordHash([REDACTED])")
    }
}

impl ToSql<Kf2PasswordHash, Pg> for PasswordHash {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Pg>,
    ) -> diesel::serialize::Result {
        write!(out, "{}", self.0)?;
        Ok(IsNull::No)
    }
}

impl FromSql<Kf2PasswordHash, Pg> for PasswordHash {
    fn from_sql(
        bytes: <Pg as diesel::backend::Backend>::RawValue<'_>,
    ) -> diesel::deserialize::Result<Self> {
        Ok(Self(argon2::PasswordHash::new(str::from_utf8(
            bytes.as_bytes(),
        )?)?))
    }
}
