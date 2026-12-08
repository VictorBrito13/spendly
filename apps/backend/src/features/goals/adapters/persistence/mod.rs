use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use sqlx::mysql::MySqlRow;
use uuid::Uuid;

use crate::features::goals::application::ports::{
    ContributionRepository, GoalRepository, MAX_CONTRIBUTIONS_RETURNED,
};
use crate::features::goals::domain::{Contribution, Goal, GoalError, GoalStatus};
use crate::shared::domain::money::Currency;

fn map_error(context: &str, error: sqlx::Error) -> GoalError {
    tracing::error!(error = %error, context, "goal persistence error");
    GoalError::Internal
}

fn goal_from_row(row: MySqlRow) -> Result<Goal, GoalError> {
    use sqlx::Row;

    let status: String = row
        .try_get("status")
        .map_err(|e| map_error("goal.status", e))?;
    Ok(Goal {
        id: row.try_get("id").map_err(|e| map_error("goal.id", e))?,
        owner_id: row
            .try_get("owner_id")
            .map_err(|e| map_error("goal.owner_id", e))?,
        name: row.try_get("name").map_err(|e| map_error("goal.name", e))?,
        target: crate::shared::domain::money::Money::new(
            row.try_get::<Decimal, _>("target_amount")
                .map_err(|e| map_error("goal.target_amount", e))?
                .normalize(),
            Currency::Mxn,
        ),
        target_date: row
            .try_get("target_date")
            .map_err(|e| map_error("goal.target_date", e))?,
        note: row.try_get("note").map_err(|e| map_error("goal.note", e))?,
        status: GoalStatus::parse(&status).ok_or_else(|| {
            tracing::error!(value = %status, "unknown goal status");
            GoalError::Internal
        })?,
        created_at: row
            .try_get("created_at")
            .map_err(|e| map_error("goal.created_at", e))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|e| map_error("goal.updated_at", e))?,
        deleted_at: row
            .try_get("deleted_at")
            .map_err(|e| map_error("goal.deleted_at", e))?,
    })
}

fn contribution_from_row(row: MySqlRow) -> Result<Contribution, GoalError> {
    use sqlx::Row;

    Ok(Contribution {
        id: row
            .try_get("id")
            .map_err(|e| map_error("contribution.id", e))?,
        owner_id: row
            .try_get("owner_id")
            .map_err(|e| map_error("contribution.owner_id", e))?,
        goal_id: row
            .try_get("goal_id")
            .map_err(|e| map_error("contribution.goal_id", e))?,
        amount: crate::shared::domain::money::Money::new(
            row.try_get::<Decimal, _>("amount")
                .map_err(|e| map_error("contribution.amount", e))?
                .normalize(),
            Currency::Mxn,
        ),
        date: row
            .try_get("date")
            .map_err(|e| map_error("contribution.date", e))?,
        note: row
            .try_get("note")
            .map_err(|e| map_error("contribution.note", e))?,
        created_at: row
            .try_get("created_at")
            .map_err(|e| map_error("contribution.created_at", e))?,
        deleted_at: row
            .try_get("deleted_at")
            .map_err(|e| map_error("contribution.deleted_at", e))?,
    })
}

pub struct MySqlGoalRepository {
    pool: MySqlPool,
}

impl MySqlGoalRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl GoalRepository for MySqlGoalRepository {
    async fn create(&self, goal: &Goal) -> Result<(), GoalError> {
        sqlx::query!(
            r#"INSERT INTO goals
               (id, owner_id, name, target_amount, target_date, note, status,
                created_at, updated_at, deleted_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NULL)"#,
            goal.id,
            goal.owner_id,
            goal.name,
            goal.target.amount,
            goal.target_date,
            goal.note.as_deref(),
            goal.status.as_str(),
            goal.created_at,
            goal.updated_at,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("goal.insert", e))?;
        Ok(())
    }

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<Goal>, GoalError> {
        let row = sqlx::query(
            r#"SELECT id, owner_id, name, target_amount, target_date, note, status,
                      created_at, updated_at, deleted_at
               FROM goals
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
        )
        .bind(id)
        .bind(owner_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("goal.find", e))?;

        row.map(goal_from_row).transpose()
    }

    async fn list(&self, owner_id: Uuid, include_archived: bool) -> Result<Vec<Goal>, GoalError> {
        let rows = if include_archived {
            sqlx::query(
                r#"SELECT id, owner_id, name, target_amount, target_date, note, status,
                          created_at, updated_at, deleted_at
                   FROM goals
                   WHERE owner_id = ? AND deleted_at IS NULL
                   ORDER BY created_at DESC, id DESC"#,
            )
            .bind(owner_id)
            .fetch_all(&self.pool)
            .await
        } else {
            sqlx::query(
                r#"SELECT id, owner_id, name, target_amount, target_date, note, status,
                          created_at, updated_at, deleted_at
                   FROM goals
                   WHERE owner_id = ? AND deleted_at IS NULL AND status = 'active'
                   ORDER BY created_at DESC, id DESC"#,
            )
            .bind(owner_id)
            .fetch_all(&self.pool)
            .await
        }
        .map_err(|e| map_error("goal.list", e))?;

        rows.into_iter().map(goal_from_row).collect()
    }

    async fn update(&self, owner_id: Uuid, goal: &Goal) -> Result<bool, GoalError> {
        let result = sqlx::query!(
            r#"UPDATE goals
               SET name = ?, target_amount = ?, target_date = ?, note = ?, status = ?,
                   updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
            goal.name,
            goal.target.amount,
            goal.target_date,
            goal.note.as_deref(),
            goal.status.as_str(),
            goal.updated_at,
            goal.id,
            owner_id,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("goal.update", e))?;
        Ok(result.rows_affected() > 0)
    }

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, GoalError> {
        let result = sqlx::query!(
            r#"UPDATE goals
               SET deleted_at = ?, updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
            deleted_at,
            updated_at,
            id,
            owner_id,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("goal.soft_delete", e))?;
        Ok(result.rows_affected() > 0)
    }
}

pub struct MySqlContributionRepository {
    pool: MySqlPool,
}

impl MySqlContributionRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ContributionRepository for MySqlContributionRepository {
    async fn create(&self, contribution: &Contribution) -> Result<(), GoalError> {
        sqlx::query!(
            r#"INSERT INTO goal_contributions
               (id, owner_id, goal_id, amount, date, note, created_at, deleted_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, NULL)"#,
            contribution.id,
            contribution.owner_id,
            contribution.goal_id,
            contribution.amount.amount,
            contribution.date,
            contribution.note.as_deref(),
            contribution.created_at,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("contribution.insert", e))?;
        Ok(())
    }

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<Contribution>, GoalError> {
        let row = sqlx::query(
            r#"SELECT id, owner_id, goal_id, amount, date, note, created_at, deleted_at
               FROM goal_contributions
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
        )
        .bind(id)
        .bind(owner_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("contribution.find", e))?;

        row.map(contribution_from_row).transpose()
    }

    async fn list_for_goal(
        &self,
        owner_id: Uuid,
        goal_id: Uuid,
        limit: u32,
    ) -> Result<Vec<Contribution>, GoalError> {
        let limit = limit.min(MAX_CONTRIBUTIONS_RETURNED);
        let rows = sqlx::query(
            r#"SELECT id, owner_id, goal_id, amount, date, note, created_at, deleted_at
               FROM goal_contributions
               WHERE owner_id = ? AND goal_id = ? AND deleted_at IS NULL
               ORDER BY date DESC, created_at DESC, id DESC
               LIMIT ?"#,
        )
        .bind(owner_id)
        .bind(goal_id)
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("contribution.list", e))?;

        rows.into_iter().map(contribution_from_row).collect()
    }

    async fn saved_total(&self, owner_id: Uuid, goal_id: Uuid) -> Result<Decimal, GoalError> {
        let total: Decimal = sqlx::query_scalar(
            r#"SELECT COALESCE(SUM(amount), CAST(0 AS DECIMAL(24,8)))
               FROM goal_contributions
               WHERE owner_id = ? AND goal_id = ? AND deleted_at IS NULL"#,
        )
        .bind(owner_id)
        .bind(goal_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| map_error("contribution.sum", e))?;
        Ok(total.normalize())
    }

    async fn count_for_goal(&self, owner_id: Uuid, goal_id: Uuid) -> Result<i64, GoalError> {
        let count: i64 = sqlx::query_scalar(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM goal_contributions
               WHERE owner_id = ? AND goal_id = ? AND deleted_at IS NULL"#,
        )
        .bind(owner_id)
        .bind(goal_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| map_error("contribution.count", e))?;
        Ok(count)
    }

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        goal_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
    ) -> Result<bool, GoalError> {
        let result = sqlx::query!(
            r#"UPDATE goal_contributions
               SET deleted_at = ?
               WHERE id = ? AND owner_id = ? AND goal_id = ? AND deleted_at IS NULL"#,
            deleted_at,
            id,
            owner_id,
            goal_id,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("contribution.soft_delete", e))?;
        Ok(result.rows_affected() > 0)
    }
}
