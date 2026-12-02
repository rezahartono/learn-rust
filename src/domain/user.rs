use async_trait::async_trait;

use super::{base_entity::BaseEntity, error::AppError};

#[derive(Clone, Debug)]
pub struct User {
    pub base: BaseEntity,
    pub email: String,
    pub password_hash: String,
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_email(&self, email: String) -> Result<Option<User>, AppError>;
    async fn create(&self, email: String, password_hash: String) -> Result<User, AppError>;
}
