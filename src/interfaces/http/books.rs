use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    domain::{
        book::{Book, NewBook},
        error::AppError,
    },
    interfaces::http::{AppState, error::ErrorResponse, extractors::AuthUser},
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct BookRequest {
    pub title: String,
    pub author: String,
    pub description: Option<String>,
    pub isbn: Option<String>,
}

impl From<BookRequest> for NewBook {
    fn from(request: BookRequest) -> Self {
        Self {
            title: request.title,
            author: request.author,
            description: request.description,
            isbn: request.isbn,
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/books",
    tag = "Books",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of books", body = [Book]),
        (status = 401, description = "Authentication required", body = ErrorResponse)
    )
)]
pub async fn list_books(
    _user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Book>>, AppError> {
    Ok(Json(state.books.list().await?))
}

#[utoipa::path(
    get,
    path = "/api/books/{id}",
    tag = "Books",
    params(("id" = Uuid, Path, description = "Book ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Book details", body = Book),
        (status = 401, description = "Authentication required", body = ErrorResponse),
        (status = 404, description = "Book not found", body = ErrorResponse)
    )
)]
pub async fn get_book(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Book>, AppError> {
    Ok(Json(state.books.get(id).await?))
}

#[utoipa::path(
    post,
    path = "/api/books",
    tag = "Books",
    request_body = BookRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Book created", body = Book),
        (status = 400, description = "Invalid book", body = ErrorResponse),
        (status = 401, description = "Authentication required", body = ErrorResponse)
    )
)]
pub async fn create_book(
    _user: AuthUser,
    State(state): State<AppState>,
    Json(request): Json<BookRequest>,
) -> Result<(StatusCode, Json<Book>), AppError> {
    let book = state.books.create(request.into()).await?;
    Ok((StatusCode::CREATED, Json(book)))
}

#[utoipa::path(
    put,
    path = "/api/books/{id}",
    tag = "Books",
    params(("id" = Uuid, Path, description = "Book ID")),
    request_body = BookRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Book updated", body = Book),
        (status = 400, description = "Invalid book", body = ErrorResponse),
        (status = 401, description = "Authentication required", body = ErrorResponse),
        (status = 404, description = "Book not found", body = ErrorResponse)
    )
)]
pub async fn update_book(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(request): Json<BookRequest>,
) -> Result<Json<Book>, AppError> {
    Ok(Json(state.books.update(id, request.into()).await?))
}

#[utoipa::path(
    delete,
    path = "/api/books/{id}",
    tag = "Books",
    params(("id" = Uuid, Path, description = "Book ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 204, description = "Book deleted"),
        (status = 401, description = "Authentication required", body = ErrorResponse),
        (status = 404, description = "Book not found", body = ErrorResponse)
    )
)]
pub async fn delete_book(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    state.books.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
