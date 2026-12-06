use std::sync::Arc;

use sqlx::MySqlPool;

use spendly_backend::features::auth::adapters::persistence::{
    MySqlRefreshTokenRepository, MySqlUserRepository,
};
use spendly_backend::features::auth::adapters::security::{
    Argon2Hasher, JwtIssuer, Sha256TokenGenerator, SystemClock,
};
use spendly_backend::features::auth::application::AuthService;
use spendly_backend::features::auth::domain::{AuthError, Role};

const PASSWORD: &str = "correct-horse-battery";

fn service(pool: &MySqlPool) -> AuthService {
    AuthService::new(
        Arc::new(MySqlUserRepository::new(pool.clone())),
        Arc::new(MySqlRefreshTokenRepository::new(pool.clone())),
        Arc::new(Argon2Hasher),
        Arc::new(JwtIssuer::new("test-secret", 900)),
        Arc::new(Sha256TokenGenerator),
        Arc::new(SystemClock),
        900,
        604_800,
    )
}

#[sqlx::test(migrations = "./migrations")]
async fn given_valid_credentials_when_login_then_issues_tokens(pool: MySqlPool) {
    let service = service(&pool);
    service
        .register("user@example.com", PASSWORD)
        .await
        .unwrap();

    let session = service.login("user@example.com", PASSWORD).await.unwrap();

    assert!(!session.access.token.is_empty());
    assert!(!session.refresh_token.is_empty());
    assert_eq!(session.user.email, "user@example.com");
    assert_eq!(session.user.role, Role::User);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_wrong_password_when_login_then_invalid_credentials(pool: MySqlPool) {
    let service = service(&pool);
    service
        .register("user@example.com", PASSWORD)
        .await
        .unwrap();

    let result = service.login("user@example.com", "not-the-password").await;

    assert!(matches!(result, Err(AuthError::InvalidCredentials)));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_existing_email_when_register_then_email_taken(pool: MySqlPool) {
    let service = service(&pool);
    service
        .register("user@example.com", PASSWORD)
        .await
        .unwrap();

    let result = service.register("USER@example.com", PASSWORD).await;

    assert!(matches!(result, Err(AuthError::EmailTaken)));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_rotated_refresh_when_reused_then_family_is_revoked(pool: MySqlPool) {
    let service = service(&pool);
    service
        .register("user@example.com", PASSWORD)
        .await
        .unwrap();

    let first = service.login("user@example.com", PASSWORD).await.unwrap();
    let second = service.refresh(&first.refresh_token).await.unwrap();

    // Replaying the old token revokes the family...
    let replay = service.refresh(&first.refresh_token).await;
    assert!(matches!(replay, Err(AuthError::InvalidRefreshToken)));

    // ...so the rotated token is no longer usable either.
    let after_revocation = service.refresh(&second.refresh_token).await;
    assert!(matches!(
        after_revocation,
        Err(AuthError::InvalidRefreshToken)
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_password_change_when_old_access_token_is_used_then_rejected(pool: MySqlPool) {
    let service = service(&pool);
    let user = service
        .register("user@example.com", PASSWORD)
        .await
        .unwrap();
    let session = service.login("user@example.com", PASSWORD).await.unwrap();

    service
        .change_password(user.id, PASSWORD, "new-correct-horse")
        .await
        .unwrap();

    assert!(matches!(
        service.authenticate(&session.access.token).await,
        Err(AuthError::InvalidToken)
    ));
    assert!(matches!(
        service.login("user@example.com", PASSWORD).await,
        Err(AuthError::InvalidCredentials)
    ));
    assert!(
        service
            .login("user@example.com", "new-correct-horse")
            .await
            .is_ok()
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn given_user_role_when_updating_users_then_forbidden(pool: MySqlPool) {
    let service = service(&pool);
    let target = service
        .register("target@example.com", PASSWORD)
        .await
        .unwrap();

    let result = service
        .update_user(Role::User, target.id, None, Some(false))
        .await;

    assert!(matches!(result, Err(AuthError::Forbidden)));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_no_super_admin_when_bootstrapped_then_one_is_created(pool: MySqlPool) {
    let service = service(&pool);

    service
        .bootstrap_admin(Some("admin@example.com"), Some(PASSWORD))
        .await
        .unwrap();

    let session = service.login("admin@example.com", PASSWORD).await.unwrap();
    assert_eq!(session.user.role, Role::SuperAdmin);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_last_super_admin_when_demoted_then_rejected(pool: MySqlPool) {
    let service = service(&pool);
    service
        .bootstrap_admin(Some("admin@example.com"), Some(PASSWORD))
        .await
        .unwrap();
    let admin = service.login("admin@example.com", PASSWORD).await.unwrap();

    let result = service
        .update_user(Role::SuperAdmin, admin.user.id, Some(Role::User), None)
        .await;

    assert!(matches!(result, Err(AuthError::LastSuperAdmin)));
}
