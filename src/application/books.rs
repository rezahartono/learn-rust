use std::sync::Arc;

use uuid::Uuid;

use crate::domain::{
    book::{Book, BookRepository, NewBook},
    error::AppError,
};

pub struct BookService<R> {
    repository: Arc<R>,
}

impl<R: BookRepository> BookService<R> {
    pub fn new(repository: Arc<R>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<Book>, AppError> {
        self.repository.list().await
    }

    pub async fn get(&self, id: Uuid) -> Result<Book, AppError> {
        self.repository.find(id).await
    }

    pub async fn create(&self, book: NewBook) -> Result<Book, AppError> {
        self.repository.create(validate_book(book)?).await
    }

    pub async fn update(&self, id: Uuid, book: NewBook) -> Result<Book, AppError> {
        self.repository.update(id, validate_book(book)?).await
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        self.repository.delete(id).await
    }
}

fn validate_book(mut book: NewBook) -> Result<NewBook, AppError> {
    book.title = book.title.trim().to_owned();
    book.author = book.author.trim().to_owned();
    if book.title.is_empty() || book.author.is_empty() {
        return Err(AppError::Validation(
            "title and author must not be empty".to_owned(),
        ));
    }
    Ok(book)
}

#[cfg(test)]
mod tests {
    use super::validate_book;
    use crate::domain::book::NewBook;

    #[test]
    fn trims_book_fields_and_requires_title_and_author() {
        let book = validate_book(NewBook {
            title: "  Clean Architecture  ".to_owned(),
            author: " Robert Martin ".to_owned(),
            description: None,
            isbn: None,
        })
        .unwrap();
        assert_eq!(book.title, "Clean Architecture");
        assert_eq!(book.author, "Robert Martin");

        assert!(
            validate_book(NewBook {
                title: " ".to_owned(),
                author: "Author".to_owned(),
                description: None,
                isbn: None,
            })
            .is_err()
        );
    }
}
