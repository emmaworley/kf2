ALTER TABLE users
ADD COLUMN onboarding_token TEXT DEFAULT NULL;

CREATE UNIQUE INDEX onboarding_token_idx
ON users (onboarding_token)
WHERE onboarding_token IS NOT NULL;
