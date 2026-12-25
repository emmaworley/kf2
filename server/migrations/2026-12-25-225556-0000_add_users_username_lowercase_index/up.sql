CREATE UNIQUE INDEX idx_users_username_lowercase
ON users (lower(username));
