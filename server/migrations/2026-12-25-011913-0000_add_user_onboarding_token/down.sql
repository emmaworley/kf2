DROP INDEX onboarding_token_idx;

ALTER TABLE users
DROP COLUMN onboarding_token;
