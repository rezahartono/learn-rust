use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, DbErr, EntityTrait,
    QueryFilter,
};
use uuid::Uuid;

use super::entities::book;

const SAMPLE_BOOKS: [(&str, &str, &str, &str); 3] = [
    (
        "9780135957059",
        "The Pragmatic Programmer",
        "David Thomas and Andrew Hunt",
        "A practical guide to software craftsmanship.",
    ),
    (
        "9780132350884",
        "Clean Code",
        "Robert C. Martin",
        "Principles and practices for writing maintainable code.",
    ),
    (
        "9780321125217",
        "Domain-Driven Design",
        "Eric Evans",
        "An approach to designing software around a shared domain model.",
    ),
];

pub async fn seed_sample_books(db: &DatabaseConnection) -> Result<usize, DbErr> {
    let mut inserted = 0;

    for (isbn, title, author, description) in SAMPLE_BOOKS {
        let existing = book::Entity::find()
            .filter(book::Column::Isbn.eq(isbn))
            .one(db)
            .await?;
        if existing.is_some() {
            continue;
        }

        book::ActiveModel {
            id: Set(Uuid::now_v7()),
            title: Set(title.to_owned()),
            author: Set(author.to_owned()),
            description: Set(Some(description.to_owned())),
            isbn: Set(Some(isbn.to_owned())),
            ..Default::default()
        }
        .insert(db)
        .await?;
        inserted += 1;
    }

    Ok(inserted)
}
