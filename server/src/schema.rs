// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(Clone, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "kf2_onboarding_token_hash"))]
    pub struct Kf2OnboardingTokenHash;
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::Kf2OnboardingTokenHash;

    users (id) {
        id -> Int4,
        username -> Text,
        password -> Text,
        onboarding_token_hash -> Nullable<Kf2OnboardingTokenHash>,
    }
}
