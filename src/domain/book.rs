use async_trait::async_trait;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{base_entity::BaseEntity, error::AppError};

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct Book {
    #[serde(flatten)]
    pub base: BaseEntity,
    pub title: String,
    pub author: String,
    pub description: Option<String>,
    pub isbn: Option<String>,
}

#[derive(Clone, Debug)]
pub struct NewBook {
    pub title: String,
    pub author: String,
    pub description: Option<String>,
    pub isbn: Option<String>,
}

#[async_trait]
pub trait BookRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Book>, AppError>;
    async fn find(&self, id: Uuid) -> Result<Book, AppError>;
    async fn create(&self, book: NewBook) -> Result<Book, AppError>;
    async fn update(&self, id: Uuid, book: NewBook) -> Result<Book, AppError>;
    async fn delete(&self, id: Uuid) -> Result<(), AppError>;
}
