DROP INDEX onboarding_token_idx
ON users;

ALTER TABLE users
DROP COLUMN onboarding_token;
