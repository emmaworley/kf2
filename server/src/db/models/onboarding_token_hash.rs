use diesel::{expression::AsExpression, pg::Pg, serialize::ToSql, sql_types::Binary};
use sha2::{Digest, Sha256};

use crate::schema::sql_types::Kf2OnboardingTokenHash;

#[derive(Debug, AsExpression)]
#[diesel(sql_type = Kf2OnboardingTokenHash)]
pub struct OnboardingTokenHash([u8; 32]);

impl From<String> for OnboardingTokenHash {
    fn from(token: String) -> Self {
        Self(Sha256::digest(token.as_bytes()).into())
    }
}

impl ToSql<Kf2OnboardingTokenHash, Pg> for OnboardingTokenHash {
    fn to_sql<'b>(
        &'b self,
        out: &mut diesel::serialize::Output<'b, '_, Pg>,
    ) -> diesel::serialize::Result {
        ToSql::<Binary, Pg>::to_sql(&self.0, out)
    }
}
