CREATE DOMAIN kf2_password_hash AS text;

CREATE TABLE users (
    id int GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username text NOT NULL,
    password_hash kf2_password_hash NOT NULL
);
