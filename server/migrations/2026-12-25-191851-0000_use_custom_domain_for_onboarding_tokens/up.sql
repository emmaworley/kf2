CREATE DOMAIN KF2_ONBOARDING_TOKEN_HASH AS BYTEA
CHECK (octet_length(VALUE) = 32);

BEGIN;

ALTER TABLE users
ALTER COLUMN onboarding_token TYPE KF2_ONBOARDING_TOKEN_HASH
USING decode(onboarding_token, 'hex');

ALTER TABLE users
RENAME COLUMN onboarding_token TO onboarding_token_hash;

COMMIT;
