use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordVerifier, SaltString};
use argon2::{Argon2, PasswordHasher as _};
use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::features::auth::application::ports::{
    AccessClaims, AccessToken, Clock, PasswordHasher, RefreshTokenGenerator, TokenIssuer,
};
use crate::features::auth::domain::{AuthError, User};

pub struct Argon2Hasher;

impl PasswordHasher for Argon2Hasher {
    fn hash(&self, password: &str) -> Result<String, AuthError> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|_| AuthError::Internal)
    }

    fn verify(&self, hash: &str, password: &str) -> Result<bool, AuthError> {
        let parsed = PasswordHash::new(hash).map_err(|_| AuthError::Internal)?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}

pub struct Sha256TokenGenerator;

impl RefreshTokenGenerator for Sha256TokenGenerator {
    fn generate(&self) -> String {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        hex::encode(bytes)
    }

    fn hash(&self, raw: &str) -> String {
        let digest = Sha256::digest(raw.as_bytes());
        hex::encode(digest)
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    jti: String,
    tv: i32,
    iat: i64,
    exp: i64,
    iss: String,
    aud: String,
}

pub struct JwtIssuer {
    encoding: EncodingKey,
    decoding: DecodingKey,
    ttl_secs: i64,
    issuer: String,
    audience: String,
}

impl JwtIssuer {
    pub fn new(secret: &str, ttl_secs: i64) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret.as_bytes()),
            decoding: DecodingKey::from_secret(secret.as_bytes()),
            ttl_secs,
            issuer: "spendly".to_string(),
            audience: "spendly-web".to_string(),
        }
    }
}

impl TokenIssuer for JwtIssuer {
    fn issue(&self, user: &User) -> Result<AccessToken, AuthError> {
        let now = Utc::now().timestamp();
        let claims = Claims {
            sub: user.id.to_string(),
            jti: Uuid::new_v4().to_string(),
            tv: user.token_version,
            iat: now,
            exp: now + self.ttl_secs,
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
        };

        let token = encode(&Header::new(Algorithm::HS256), &claims, &self.encoding)
            .map_err(|_| AuthError::Internal)?;

        Ok(AccessToken {
            token,
            expires_in: self.ttl_secs,
        })
    }

    fn verify(&self, token: &str) -> Result<AccessClaims, AuthError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.set_audience(&[self.audience.as_str()]);
        validation.leeway = 30;

        let data = decode::<Claims>(token, &self.decoding, &validation).map_err(|err| match err
            .kind()
        {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
            _ => AuthError::InvalidToken,
        })?;

        let user_id = Uuid::parse_str(&data.claims.sub).map_err(|_| AuthError::InvalidToken)?;
        Ok(AccessClaims {
            user_id,
            jwt_id: data.claims.jti,
            token_version: data.claims.tv,
        })
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "tests assert on crypto round-trips")]
mod tests {
    use super::*;
    use crate::features::auth::domain::Role;

    fn user(token_version: i32) -> User {
        User {
            id: Uuid::new_v4(),
            email: "a@example.com".to_string(),
            password_hash: String::new(),
            role: Role::User,
            active: true,
            token_version,
        }
    }

    #[test]
    fn argon2_hash_round_trips() {
        let hasher = Argon2Hasher;
        let hash = hasher.hash("a-long-password").unwrap();
        assert!(hasher.verify(&hash, "a-long-password").unwrap());
        assert!(!hasher.verify(&hash, "wrong-password").unwrap());
    }

    #[test]
    fn refresh_tokens_are_random_and_hashed() {
        let generator = Sha256TokenGenerator;
        let first = generator.generate();
        let second = generator.generate();
        assert_ne!(first, second);
        assert_eq!(generator.hash(&first).len(), 64);
    }

    #[test]
    fn jwt_round_trips_claims() {
        let issuer = JwtIssuer::new("test-secret", 900);
        let user = user(3);
        let issued = issuer.issue(&user).unwrap();
        let claims = issuer.verify(&issued.token).unwrap();

        assert_eq!(claims.user_id, user.id);
        assert_eq!(claims.token_version, 3);
    }

    #[test]
    fn expired_jwt_is_rejected() {
        let issuer = JwtIssuer::new("test-secret", -120);
        let issued = issuer.issue(&user(0)).unwrap();
        assert!(matches!(
            issuer.verify(&issued.token),
            Err(AuthError::TokenExpired)
        ));
    }

    #[test]
    fn jwt_with_wrong_secret_is_rejected() {
        let issued = JwtIssuer::new("secret-a", 900).issue(&user(0)).unwrap();
        let verifier = JwtIssuer::new("secret-b", 900);
        assert!(matches!(
            verifier.verify(&issued.token),
            Err(AuthError::InvalidToken)
        ));
    }
}
