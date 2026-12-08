use std::sync::Arc;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use sqlx::MySqlPool;
use uuid::Uuid;

use spendly_backend::features::goals::GoalService;
use spendly_backend::features::goals::adapters::persistence::{
    MySqlContributionRepository, MySqlGoalRepository,
};
use spendly_backend::features::goals::application::ports::{AuditEvent, AuditSink, Clock};
use spendly_backend::features::goals::domain::{
    GoalChanges, GoalError, GoalStatus, NewContribution, NewGoal, mxn,
};

struct FixedClock(DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

struct NoopAudit;

impl AuditSink for NoopAudit {
    fn record(&self, _event: AuditEvent) {}
}

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

fn amount(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

fn service(pool: MySqlPool) -> Arc<GoalService> {
    Arc::new(GoalService::new(
        Arc::new(MySqlGoalRepository::new(pool.clone())),
        Arc::new(MySqlContributionRepository::new(pool)),
        Arc::new(FixedClock(
            Utc.with_ymd_and_hms(2026, 12, 7, 12, 0, 0).unwrap(),
        )),
        Arc::new(NoopAudit),
    ))
}

async fn create_user(pool: &MySqlPool, email: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES (?, ?, 'test-hash')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    id
}

fn new_goal(name: &str) -> NewGoal {
    NewGoal {
        name: name.to_string(),
        target: mxn(amount("12000.00")),
        target_date: Some(date("2027-06-07")),
        note: None,
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_goal_and_contributions_when_listed_then_progress_and_pace(pool: MySqlPool) {
    let service = service(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;

    let created = service
        .create(owner, new_goal("Viaje a Europa"))
        .await
        .unwrap();
    service
        .add_contribution(
            owner,
            created.goal.id,
            NewContribution {
                amount: mxn(amount("2000.00")),
                date: date("2026-12-01"),
                note: None,
            },
        )
        .await
        .unwrap();

    let views = service.list(owner, false).await.unwrap();
    assert_eq!(views.len(), 1);
    let view = &views[0];
    assert_eq!(view.goal.name, "Viaje a Europa");
    assert_eq!(view.progress.saved, mxn(amount("2000.00")));
    assert_eq!(view.progress.remaining, mxn(amount("10000.00")));
    assert_eq!(view.contributions_count, 1);
    assert_eq!(view.pace.as_ref().unwrap().months_left, 6);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_owner_a_goal_when_owner_b_reads_then_not_found(pool: MySqlPool) {
    let service = service(pool.clone());
    let owner_a = create_user(&pool, "a@example.com").await;
    let owner_b = create_user(&pool, "b@example.com").await;

    let created = service.create(owner_a, new_goal("Meta A")).await.unwrap();

    assert!(matches!(
        service.get(owner_b, created.goal.id).await,
        Err(GoalError::NotFound)
    ));
    assert!(service.list(owner_b, false).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn given_archived_goal_when_contributing_then_archived_error(pool: MySqlPool) {
    let service = service(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;
    let created = service.create(owner, new_goal("Meta")).await.unwrap();

    service
        .update(
            owner,
            created.goal.id,
            GoalChanges {
                status: Some(GoalStatus::Archived),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let result = service
        .add_contribution(
            owner,
            created.goal.id,
            NewContribution {
                amount: mxn(amount("100.00")),
                date: date("2026-12-01"),
                note: None,
            },
        )
        .await;
    assert!(matches!(result, Err(GoalError::GoalArchived)));
    assert!(service.list(owner, false).await.unwrap().is_empty());
    assert_eq!(service.list(owner, true).await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_deleted_contribution_when_progress_computed_then_excluded(pool: MySqlPool) {
    let service = service(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;
    let created = service.create(owner, new_goal("Meta")).await.unwrap();

    let contribution = service
        .add_contribution(
            owner,
            created.goal.id,
            NewContribution {
                amount: mxn(amount("500.00")),
                date: date("2026-12-01"),
                note: None,
            },
        )
        .await
        .unwrap();

    service
        .delete_contribution(owner, created.goal.id, contribution.id)
        .await
        .unwrap();

    let view = service.get(owner, created.goal.id).await.unwrap();
    assert_eq!(view.progress.saved, mxn(Decimal::ZERO));
    assert_eq!(view.contributions_count, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_goal_when_deleted_then_absent_from_lists(pool: MySqlPool) {
    let service = service(pool.clone());
    let owner = create_user(&pool, "owner@example.com").await;
    let created = service.create(owner, new_goal("Meta")).await.unwrap();

    service.delete(owner, created.goal.id).await.unwrap();

    assert!(service.list(owner, true).await.unwrap().is_empty());
    assert!(matches!(
        service.get(owner, created.goal.id).await,
        Err(GoalError::NotFound)
    ));
}
