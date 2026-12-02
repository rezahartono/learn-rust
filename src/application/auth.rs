use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{error::AppError, user::UserRepository};

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: String,
    pub user: AuthenticatedUser,
}

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct AuthenticatedUser {
    pub id: Uuid,
    pub email: String,
}

#[derive(Deserialize, Serialize)]
struct Claims {
    sub: String,
    exp: usize,
}

pub struct AuthService<R> {
    repository: Arc<R>,
    jwt_secret: String,
}

impl<R: UserRepository> AuthService<R> {
    pub fn new(repository: Arc<R>, jwt_secret: String) -> Self {
        Self {
            repository,
            jwt_secret,
        }
    }

    pub fn authenticate_token(&self, token: &str) -> Result<Uuid, AppError> {
        let claims = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized)?
        .claims;
        Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)
    }

    pub async fn register(
        &self,
        email: String,
        password: String,
    ) -> Result<AuthResponse, AppError> {
        let email = normalize_email(email)?;
        validate_password(&password)?;
        if self
            .repository
            .find_by_email(email.clone())
            .await?
            .is_some()
        {
            return Err(AppError::Conflict);
        }

        let password_hash = tokio::task::spawn_blocking(move || hash_password(password))
            .await
            .map_err(|error| {
                tracing::error!(error = %error, "password hashing task failed");
                AppError::Internal
            })??;
        let user = self.repository.create(email, password_hash).await?;
        self.issue_token(user.base.id, user.email)
    }

    pub async fn login(&self, email: String, password: String) -> Result<AuthResponse, AppError> {
        let email = normalize_email(email)?;
        let user = self
            .repository
            .find_by_email(email)
            .await?
            .ok_or(AppError::Unauthorized)?;
        let password_hash = user.password_hash.clone();
        let valid = tokio::task::spawn_blocking(move || verify_password(password, password_hash))
            .await
            .map_err(|error| {
                tracing::error!(error = %error, "password verification task failed");
                AppError::Internal
            })??;
        if !valid {
            return Err(AppError::Unauthorized);
        }
        self.issue_token(user.base.id, user.email)
    }

    fn issue_token(&self, id: Uuid, email: String) -> Result<AuthResponse, AppError> {
        let expires_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| AppError::Internal)?
            .as_secs()
            + 60 * 60;
        let claims = Claims {
            sub: id.to_string(),
            exp: expires_at as usize,
        };
        let access_token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|error| {
            tracing::error!(error = %error, "failed to issue JWT");
            AppError::Internal
        })?;

        Ok(AuthResponse {
            access_token,
            token_type: "Bearer".to_owned(),
            user: AuthenticatedUser { id, email },
        })
    }
}

fn normalize_email(email: String) -> Result<String, AppError> {
    let email = email.trim().to_lowercase();
    if !email.contains('@') || email.len() > 254 {
        return Err(AppError::Validation("a valid email is required".to_owned()));
    }
    Ok(email)
}

fn validate_password(password: &str) -> Result<(), AppError> {
    if !(8..=128).contains(&password.len()) {
        return Err(AppError::Validation(
            "password must contain between 8 and 128 bytes".to_owned(),
        ));
    }
    Ok(())
}

fn hash_password(password: String) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| {
            tracing::error!(error = %error, "failed to hash password");
            AppError::Internal
        })
}

fn verify_password(password: String, encoded_hash: String) -> Result<bool, AppError> {
    let hash = PasswordHash::new(&encoded_hash).map_err(|error| {
        tracing::error!(error = %error, "stored password hash is invalid");
        AppError::Internal
    })?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &hash)
        .is_ok())
}

#[cfg(test)]
mod tests {
    use super::{hash_password, normalize_email, validate_password, verify_password};

    #[test]
    fn normalizes_email_and_rejects_malformed_values() {
        assert_eq!(
            normalize_email(" Reader@Example.com ".to_owned()).unwrap(),
            "reader@example.com"
        );
        assert!(normalize_email("not-an-email".to_owned()).is_err());
    }

    #[test]
    fn accepts_only_passwords_within_the_supported_length() {
        assert!(validate_password("password-123").is_ok());
        assert!(validate_password("short").is_err());
        assert!(validate_password(&"x".repeat(129)).is_err());
    }

    #[test]
    fn hashes_password_and_verifies_only_the_matching_value() {
        let encoded_hash = hash_password("strong-password".to_owned()).unwrap();
        assert_ne!(encoded_hash, "strong-password");
        assert!(verify_password("strong-password".to_owned(), encoded_hash.clone()).unwrap());
        assert!(!verify_password("incorrect-password".to_owned(), encoded_hash).unwrap());
    }
}
