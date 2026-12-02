mod application;
mod domain;
mod infrastructure;
mod interfaces;

use std::{env, net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Router,
    http::{
        HeaderValue, Method,
        header::{AUTHORIZATION, CONTENT_TYPE, HeaderName},
    },
};
use sea_orm::Database;
use sea_orm_migration::MigratorTrait;
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};
use tower_http::cors::CorsLayer;
use tracing_subscriber::EnvFilter;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    application::{auth::AuthService, books::BookService},
    domain::error::AppError,
    infrastructure::migrations::Migrator,
    infrastructure::repositories::{SeaOrmBookRepository, SeaOrmUserRepository},
    infrastructure::seeders::seed_sample_books,
    interfaces::http::{AppState, auth, books, openapi::ApiDoc},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    if jwt_secret.len() < 32 {
        anyhow::bail!("JWT_SECRET must contain at least 32 bytes");
    }

    let db = Database::connect(&database_url).await?;
    Migrator::up(&db, None).await?;
    let seeded_books = seed_sample_books(&db).await?;
    if seeded_books > 0 {
        tracing::info!(seeded_books, "inserted sample books");
    }

    let book_repository = Arc::new(SeaOrmBookRepository::new(db.clone()));
    let user_repository = Arc::new(SeaOrmUserRepository::new(db));
    let auth = Arc::new(AuthService::new(user_repository, jwt_secret));
    seed_admin(&auth).await?;
    let state = AppState {
        books: Arc::new(BookService::new(book_repository)),
        auth,
    };

    let (api_router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(utoipa_axum::routes!(auth::register))
        .routes(utoipa_axum::routes!(auth::login))
        .routes(utoipa_axum::routes!(books::list_books, books::create_book))
        .routes(utoipa_axum::routes!(
            books::get_book,
            books::update_book,
            books::delete_book
        ))
        .with_state(state)
        .split_for_parts();

    let app = Router::new()
        .merge(api_router)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api));

    let rate_limit_per_minute = env::var("RATE_LIMIT_REQUESTS_PER_MINUTE")
        .unwrap_or_else(|_| "60".to_owned())
        .parse::<u32>()?;
    if !(1..=60_000).contains(&rate_limit_per_minute) {
        anyhow::bail!("RATE_LIMIT_REQUESTS_PER_MINUTE must be between 1 and 60000");
    }

    let rate_limit_config = GovernorConfigBuilder::default()
        .per_millisecond(60_000 / rate_limit_per_minute as u64)
        .burst_size(rate_limit_per_minute)
        .finish()
        .ok_or_else(|| anyhow::anyhow!("invalid rate-limit configuration"))?;
    let limiter = rate_limit_config.limiter().clone();
    tokio::spawn(async move {
        let mut cleanup = tokio::time::interval(Duration::from_secs(60));
        loop {
            cleanup.tick().await;
            limiter.retain_recent();
        }
    });

    let cors_origins = env::var("CORS_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000,http://127.0.0.1:3000".to_owned());
    let cors = cors_layer(&cors_origins)?;
    let app = app.layer(GovernorLayer::new(rate_limit_config)).layer(cors);

    let address: SocketAddr = env::var("SERVER_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse()?;
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!("e-library API listening on http://{address}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}

fn parse_cors_origins(origins: &str) -> anyhow::Result<Vec<HeaderValue>> {
    let origins = origins
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(HeaderValue::from_str)
        .collect::<Result<Vec<_>, _>>()?;
    if origins.is_empty() {
        anyhow::bail!("CORS_ORIGINS must contain at least one valid origin");
    }
    Ok(origins)
}

fn cors_layer(origins: &str) -> anyhow::Result<CorsLayer> {
    Ok(CorsLayer::new()
        .allow_origin(parse_cors_origins(origins)?)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE])
        .expose_headers([
            HeaderName::from_static("x-ratelimit-limit"),
            HeaderName::from_static("x-ratelimit-remaining"),
            HeaderName::from_static("x-ratelimit-after"),
            axum::http::header::RETRY_AFTER,
        ])
        .max_age(Duration::from_secs(3600)))
}

async fn seed_admin(auth: &AuthService<SeaOrmUserRepository>) -> anyhow::Result<()> {
    match (
        env::var("ADMIN_EMAIL").ok(),
        env::var("ADMIN_PASSWORD").ok(),
    ) {
        (Some(email), Some(password)) => match auth.register(email, password).await {
            Ok(_) => tracing::info!("created configured admin account"),
            Err(AppError::Conflict) => {
                tracing::info!("configured admin account already exists; leaving it unchanged")
            }
            Err(error) => return Err(error.into()),
        },
        (None, None) => {
            tracing::info!("ADMIN_EMAIL and ADMIN_PASSWORD are unset; skipping admin seeding")
        }
        _ => anyhow::bail!("ADMIN_EMAIL and ADMIN_PASSWORD must both be set for admin seeding"),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::net::SocketAddr;

    use axum::{
        Router,
        body::Body,
        extract::ConnectInfo,
        http::{Method, Request, StatusCode, header},
        routing::get,
    };
    use tower::ServiceExt;
    use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};

    use super::{cors_layer, parse_cors_origins};

    #[test]
    fn parses_multiple_cors_origins_and_rejects_empty_configuration() {
        let origins =
            parse_cors_origins(" https://library.example, http://localhost:5173 ").unwrap();
        assert_eq!(origins.len(), 2);
        assert_eq!(origins[0], "https://library.example");
        assert!(parse_cors_origins(" , ").is_err());
        assert!(parse_cors_origins("not valid\norigin").is_err());
    }

    #[tokio::test]
    async fn cors_preflight_is_allowed_and_requests_are_rate_limited_by_peer_ip() {
        let config = GovernorConfigBuilder::default()
            .per_second(30)
            .burst_size(2)
            .finish()
            .unwrap();
        let app = Router::new()
            .route("/", get(|| async { "ok" }))
            .layer(GovernorLayer::new(config))
            .layer(cors_layer("http://localhost:5173").unwrap());
        let peer: SocketAddr = "127.0.0.1:12345".parse().unwrap();

        let mut preflight = Request::builder()
            .method(Method::OPTIONS)
            .uri("/")
            .header(header::ORIGIN, "http://localhost:5173")
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
            .body(Body::empty())
            .unwrap();
        preflight.extensions_mut().insert(ConnectInfo(peer));
        let response = app.clone().oneshot(preflight).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            "http://localhost:5173"
        );

        for _ in 0..2 {
            let mut request = Request::builder()
                .uri("/")
                .header(header::ORIGIN, "http://localhost:5173")
                .body(Body::empty())
                .unwrap();
            request.extensions_mut().insert(ConnectInfo(peer));
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
                "http://localhost:5173"
            );
        }

        let mut limited_request = Request::builder()
            .uri("/")
            .header(header::ORIGIN, "http://localhost:5173")
            .body(Body::empty())
            .unwrap();
        limited_request.extensions_mut().insert(ConnectInfo(peer));
        let response = app.oneshot(limited_request).await.unwrap();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(response.headers().contains_key(header::RETRY_AFTER));
        assert_eq!(
            response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
            "http://localhost:5173"
        );
    }
}
