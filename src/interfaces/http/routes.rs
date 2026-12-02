use utoipa::{openapi::OpenApi as OpenApiSpec};
use utoipa_axum::router::OpenApiRouter;

use super::{
    AppState, auth, books,
    openapi::{ApiV1Doc, ApiV2Doc},
};

pub fn api_v1_router() -> OpenApiRouter<AppState> {
    versioned_api_router(<ApiV1Doc as utoipa::OpenApi>::openapi(), "/v1")
}

pub fn api_v2_router() -> OpenApiRouter<AppState> {
    versioned_api_router(<ApiV2Doc as utoipa::OpenApi>::openapi(), "/v2")
}

fn versioned_api_router(openapi: OpenApiSpec, version_path: &str) -> OpenApiRouter<AppState> {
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

    OpenApiRouter::with_openapi(openapi).nest(
        "/api",
        OpenApiRouter::new().nest(
            version_path,
            OpenApiRouter::new()
                .nest("/auth", auth_routes)
                .nest("/books", book_routes),
        ),
    )
}
