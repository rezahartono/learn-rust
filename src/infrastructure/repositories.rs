use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder,
};
use uuid::Uuid;

use crate::domain::{
    base_entity::BaseEntity,
    book::{Book, BookRepository, NewBook},
    error::AppError,
    user::{User, UserRepository},
};

use super::entities::{book, user};

pub struct SeaOrmBookRepository {
    db: DatabaseConnection,
}

impl SeaOrmBookRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl BookRepository for SeaOrmBookRepository {
    async fn list(&self) -> Result<Vec<Book>, AppError> {
        book::Entity::find()
            .order_by_asc(book::Column::Title)
            .all(&self.db)
            .await
            .map(|models| models.into_iter().map(Into::into).collect())
            .map_err(Into::into)
    }

    async fn find(&self, id: Uuid) -> Result<Book, AppError> {
        book::Entity::find_by_id(id)
            .one(&self.db)
            .await?
            .map(Into::into)
            .ok_or(AppError::NotFound)
    }

    async fn create(&self, new_book: NewBook) -> Result<Book, AppError> {
        let model = book::ActiveModel {
            id: Set(Uuid::now_v7()),
            title: Set(new_book.title),
            author: Set(new_book.author),
            description: Set(new_book.description),
            isbn: Set(new_book.isbn),
            ..Default::default()
        }
        .insert(&self.db)
        .await?;
        Ok(model.into())
    }

    async fn update(&self, id: Uuid, new_book: NewBook) -> Result<Book, AppError> {
        let mut model: book::ActiveModel = book::Entity::find_by_id(id)
            .one(&self.db)
            .await?
            .ok_or(AppError::NotFound)?
            .into();
        model.title = Set(new_book.title);
        model.author = Set(new_book.author);
        model.description = Set(new_book.description);
        model.isbn = Set(new_book.isbn);
        model.updated_at = Set(Utc::now().fixed_offset());
        Ok(model.update(&self.db).await?.into())
    }

    async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = book::Entity::delete_by_id(id).exec(&self.db).await?;
        if result.rows_affected == 0 {
            return Err(AppError::NotFound);
        }
        Ok(())
    }
}

impl From<book::Model> for Book {
    fn from(model: book::Model) -> Self {
        Self {
            base: BaseEntity {
                id: model.id,
                created_at: model.created_at.with_timezone(&Utc),
                updated_at: model.updated_at.with_timezone(&Utc),
            },
            title: model.title,
            author: model.author,
            description: model.description,
            isbn: model.isbn,
        }
    }
}

pub struct SeaOrmUserRepository {
    db: DatabaseConnection,
}

impl SeaOrmUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for SeaOrmUserRepository {
    async fn find_by_email(&self, email: String) -> Result<Option<User>, AppError> {
        user::Entity::find()
            .filter(user::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map(|model| model.map(Into::into))
            .map_err(Into::into)
    }

    async fn create(&self, email: String, password_hash: String) -> Result<User, AppError> {
        let model = user::ActiveModel {
            id: Set(Uuid::now_v7()),
            email: Set(email),
            password_hash: Set(password_hash),
            ..Default::default()
        }
        .insert(&self.db)
        .await?;
        Ok(model.into())
    }
}

impl From<user::Model> for User {
    fn from(model: user::Model) -> Self {
        Self {
            base: BaseEntity {
                id: model.id,
                created_at: model.created_at.with_timezone(&Utc),
                updated_at: model.updated_at.with_timezone(&Utc),
            },
            email: model.email,
            password_hash: model.password_hash,
        }
    }
}
