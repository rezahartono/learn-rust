use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use super::{auth::Credentials, books::BookRequest};
use crate::application::auth::{AuthResponse, AuthenticatedUser};
use crate::domain::base_entity::BaseEntity;
use crate::domain::book::Book;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "E-Library REST API v1",
        description = "API versi 1 untuk autentikasi pengguna dan pengelolaan koleksi buku e-library. Endpoint buku memerlukan JWT Bearer token.",
        version = "1.0.0"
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
pub struct ApiV1Doc;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "E-Library REST API v2",
        description = "API versi 2 untuk autentikasi pengguna dan pengelolaan koleksi buku e-library. Endpoint buku memerlukan JWT Bearer token.",
        version = "2.0.0"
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
pub struct ApiV2Doc;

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
    use utoipa::OpenApi;

    use crate::interfaces::http::{
        openapi::{ApiV1Doc, ApiV2Doc},
        routes::{api_v1_router, api_v2_router},
    };

    #[test]
    fn documents_authentication_and_book_routes() {
        let openapi_v1 = api_v1_router().to_openapi();
        assert_eq!(openapi_v1.info.title, "E-Library REST API v1");
        assert_eq!(openapi_v1.info.version, "1.0.0");
        assert!(openapi_v1.info.description.is_some());
        assert!(openapi_v1.paths.paths.contains_key("/api/v1/auth/register"));
        assert!(openapi_v1.paths.paths.contains_key("/api/v1/auth/login"));
        assert!(openapi_v1.paths.paths.contains_key("/api/v1/books"));
        assert!(openapi_v1.paths.paths.contains_key("/api/v1/books/{id}"));

        let openapi = serde_json::to_value(openapi_v1).unwrap();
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

        let metadata_only = ApiV1Doc::openapi();
        assert_eq!(metadata_only.info.title, "E-Library REST API v1");

        let openapi_v2 = api_v2_router().to_openapi();
        assert_eq!(openapi_v2.info.title, "E-Library REST API v2");
        assert_eq!(openapi_v2.info.version, "2.0.0");
        assert!(openapi_v2.paths.paths.contains_key("/api/v2/auth/register"));
        assert!(openapi_v2.paths.paths.contains_key("/api/v2/auth/login"));
        assert!(openapi_v2.paths.paths.contains_key("/api/v2/books"));
        assert!(openapi_v2.paths.paths.contains_key("/api/v2/books/{id}"));
        assert_eq!(ApiV2Doc::openapi().info.version, "2.0.0");
    }
}
