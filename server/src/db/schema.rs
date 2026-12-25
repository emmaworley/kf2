// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(Clone, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "kf2_onboarding_token_hash"))]
    pub struct Kf2OnboardingTokenHash;

    #[derive(Clone, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "kf2_password_hash"))]
    pub struct Kf2PasswordHash;
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::Kf2OnboardingTokenHash;

    onboarding_tokens (hash) {
        hash -> Kf2OnboardingTokenHash,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::Kf2PasswordHash;

    users (id) {
        id -> Int4,
        username -> Text,
        password_hash -> Kf2PasswordHash,
    }
}

diesel::allow_tables_to_appear_in_same_query!(onboarding_tokens, users,);
