BEGIN;

ALTER TABLE users
RENAME COLUMN onboarding_token_hash TO onboarding_token;

ALTER TABLE users
ALTER COLUMN onboarding_token TYPE TEXT
USING encode(onboarding_token, 'hex');

COMMIT;

DROP DOMAIN KF2_ONBOARDING_TOKEN_HASH;
