use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use super::{auth::Credentials, books::BookRequest};
use crate::application::auth::{AuthResponse, AuthenticatedUser};
use crate::domain::base_entity::BaseEntity;
use crate::domain::book::Book;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "E-Library REST API",
        description = "REST API untuk autentikasi pengguna dan pengelolaan koleksi buku e-library. Endpoint buku memerlukan JWT Bearer token.",
        version = env!("CARGO_PKG_VERSION")
    ),
    paths(
        super::auth::register,
        super::auth::login,
        super::books::list_books,
        super::books::get_book,
        super::books::create_book,
        super::books::update_book,
        super::books::delete_book
    ),
    components(schemas(
        Credentials,
        BookRequest,
        Book,
        BaseEntity,
        AuthResponse,
        AuthenticatedUser,
        super::error::ErrorResponse
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "Authentication", description = "Account registration and login"),
        (name = "Books", description = "JWT-protected library book management")
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ApiDoc;
    use utoipa::OpenApi;

    #[test]
    fn documents_authentication_and_book_routes() {
        let openapi = ApiDoc::openapi();
        assert_eq!(openapi.info.title, "E-Library REST API");
        assert_eq!(openapi.info.version, env!("CARGO_PKG_VERSION"));
        assert!(openapi.info.description.is_some());
        assert!(openapi.paths.paths.contains_key("/api/auth/register"));
        assert!(openapi.paths.paths.contains_key("/api/auth/login"));
        assert!(openapi.paths.paths.contains_key("/api/books"));
        assert!(openapi.paths.paths.contains_key("/api/books/{id}"));

        let openapi = serde_json::to_value(openapi).unwrap();
        let book_schema = &openapi["components"]["schemas"]["Book"];
        assert_eq!(
            book_schema["allOf"][0]["$ref"],
            "#/components/schemas/BaseEntity"
        );
        let base_properties = openapi["components"]["schemas"]["BaseEntity"]["properties"]
            .as_object()
            .unwrap();
        assert!(base_properties.contains_key("id"));
        assert!(base_properties.contains_key("created_at"));
        assert!(base_properties.contains_key("updated_at"));
    }
}
