-- One MySQL server, one schema per project. Runs only on first initialization.
--
-- Spendly owns `spendly`; projects 2 and 3 own `pro2` and `pro3`. Add their
-- users/grants in a separate file once their credentials are decided
-- (see 02-projects.sql.example).

CREATE DATABASE IF NOT EXISTS spendly
  CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;
CREATE DATABASE IF NOT EXISTS pro2
  CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;
CREATE DATABASE IF NOT EXISTS pro3
  CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;

-- The entrypoint creates MYSQL_USER with rights on MYSQL_DATABASE (spendly).
GRANT ALL PRIVILEGES ON spendly.* TO 'spendly'@'%';
FLUSH PRIVILEGES;
