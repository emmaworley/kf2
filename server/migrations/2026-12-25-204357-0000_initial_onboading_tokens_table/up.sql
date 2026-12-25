CREATE DOMAIN kf2_onboarding_token_hash AS bytea
CHECK (octet_length(VALUE) = 32);

CREATE TABLE onboarding_tokens (
    hash kf2_onboarding_token_hash PRIMARY KEY
);
