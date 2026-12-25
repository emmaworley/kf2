use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::serialize::{self, Output, ToSql};
use diesel::sql_types::Text;
use sha2::{Digest, Sha256};

#[derive(Debug, AsExpression)]
#[diesel(sql_type = Text)]
pub struct OnboardingToken([u8; 32]);

impl OnboardingToken {
    pub fn new(token: String) -> Self {
        Self(Sha256::digest(token.as_bytes()).into())
    }
}

impl ToSql<Text, Pg> for OnboardingToken {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        ToSql::<Text, Pg>::to_sql(&hex::encode(self.0), &mut out.reborrow())
    }
}
