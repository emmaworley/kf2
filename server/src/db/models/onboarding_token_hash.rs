use diesel::{expression::AsExpression, pg::Pg, serialize::ToSql, sql_types::Binary};
use sha2::{Digest, Sha256};

use crate::db::schema::sql_types::Kf2OnboardingTokenHash;

#[derive(AsExpression)]
#[diesel(sql_type = Kf2OnboardingTokenHash)]
pub struct OnboardingTokenHash([u8; 32]);

impl OnboardingTokenHash {
    pub fn hash(token: String) -> Self {
        Self(Sha256::digest(token.as_bytes()).into())
    }
}

impl std::fmt::Debug for OnboardingTokenHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OnboardingTokenHash([REDACTED])")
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
