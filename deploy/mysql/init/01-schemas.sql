-- Spendly schema. Runs only on a fresh MySQL data volume.
-- Other projects keep their own databases (for example cafe-nube uses
-- PostgreSQL); add more schemas here only if they are moved onto this server.

CREATE DATABASE IF NOT EXISTS spendly
  CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;

-- The entrypoint creates MYSQL_USER with rights on MYSQL_DATABASE (spendly).
GRANT ALL PRIVILEGES ON spendly.* TO 'spendly'@'%';
FLUSH PRIVILEGES;
