use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use super::{AppState, auth, books, openapi::ApiV1Doc};

pub fn api_v1_router() -> OpenApiRouter<AppState> {
    let auth_routes = OpenApiRouter::new()
        .routes(utoipa_axum::routes!(auth::register))
        .routes(utoipa_axum::routes!(auth::login));

    let book_routes = OpenApiRouter::new()
        .routes(utoipa_axum::routes!(books::list_books, books::create_book))
        .routes(utoipa_axum::routes!(
            books::get_book,
            books::update_book,
            books::delete_book
        ));

    OpenApiRouter::with_openapi(ApiV1Doc::openapi()).nest(
        "/api",
        OpenApiRouter::new().nest(
            "/v1",
            OpenApiRouter::new()
                .nest("/auth", auth_routes)
                .nest("/books", book_routes),
        ),
    )
}
