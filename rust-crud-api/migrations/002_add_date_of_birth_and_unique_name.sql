ALTER TABLE users
ADD COLUMN date_of_birth DATE;

CREATE UNIQUE INDEX users_name_unique_idx ON users (name);
