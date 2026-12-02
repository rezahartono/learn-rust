pub mod auth;
pub mod books;
pub mod error;
pub mod extractors;
pub mod openapi;
pub mod routes;

use std::sync::Arc;

use crate::application::{auth::AuthService, books::BookService};
use crate::infrastructure::repositories::{SeaOrmBookRepository, SeaOrmUserRepository};

#[derive(Clone)]
pub struct AppState {
    pub books: Arc<BookService<SeaOrmBookRepository>>,
    pub auth: Arc<AuthService<SeaOrmUserRepository>>,
}
