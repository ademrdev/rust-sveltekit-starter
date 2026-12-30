//! HTTP incoming adapter, built on Axum.
//!
//! # Purpose
//!
//! The JSON API (`/api/notes`, `/api/config`), health and
//! readiness endpoints, RFC 9457 problem+json errors with stable
//! codes and correlation IDs, and — behind the `embed-web`
//! feature — the embedded `SvelteKit` static build, so the website
//! binary deploys as a single file. Boundary DTOs live in
//! [`dto`]; TypeScript types are generated from them with ts-rs.
//!
//! Cross-cutting behaviour:
//! - Every request carries a correlation ID (see
//!   [`correlation`]), echoed in the response header, present in
//!   problem bodies, and attached to the request tracing span.
//! - Errors are logged once at this boundary; 500s return a
//!   generic detail (see [`problem`]).
//! - Compression middleware applies to the API only; static files
//!   use precompressed siblings (see [`static_files`]).
//! - Authentication is a seam, not a system: the single extractor
//!   point is documented in [`auth`].
//!
//! # Boundaries
//!
//! Depends on `application`, `domain` and `config` (for the
//! allowlisted [`PublicConfig`]). It opens no database and reads
//! no environment; the composition root wires the service,
//! readiness check and public config into [`router`].
//!
//! # Removal
//!
//! The notes routes and DTOs are part of the removable example
//! slice. Health/readiness, problem responses, correlation IDs,
//! the auth seam and static serving are template infrastructure.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod auth;
pub mod correlation;
pub mod dto;
mod notes;
pub mod problem;
pub mod static_files;

#[cfg(feature = "embed-web")]
mod embed;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use application::{NoteRepository, NotesService, ReadinessCheck};
use axum::extract::{Extension, State};
use axum::http::{HeaderMap, HeaderValue, Method, Uri, header};
use axum::response::Response;
use axum::routing::{any, get, post};
use axum::{Json, Router, middleware};
use config::PublicConfig;
use tower_http::compression::CompressionLayer;

use correlation::{CorrelationId, correlation_middleware};
use dto::PublicConfigDto;
use problem::ProblemResponse;
use static_files::AssetProvider;
#[cfg(not(feature = "embed-web"))]
use static_files::NoAssets;

/// Shared handler state. Cheap to clone: every field is an `Arc`
/// or a small value.
pub struct AppState<R> {
    /// The notes use cases.
    service: Arc<NotesService<R>>,
    /// Allowlisted public configuration for `GET /api/config`.
    public_config: PublicConfig,
    /// Readiness probe for `GET /ready`.
    readiness: Arc<dyn ReadinessCheck>,
    /// Static asset source for the web build.
    assets: Arc<dyn AssetProvider>,
}

impl<R> Clone for AppState<R> {
    fn clone(&self) -> Self {
        Self {
            service: Arc::clone(&self.service),
            public_config: self.public_config.clone(),
            readiness: Arc::clone(&self.readiness),
            assets: Arc::clone(&self.assets),
        }
    }
}

/// Builds the full HTTP router: API, health/readiness, and the
/// static fallback (embedded web build with `embed-web`, API-only
/// 404s without it).
pub fn router<R: NoteRepository + 'static>(
    service: Arc<NotesService<R>>,
    public_config: PublicConfig,
    readiness: Arc<dyn ReadinessCheck>,
) -> Router {
    router_with_assets(service, public_config, readiness, default_assets())
}

/// Builds the router with an explicit asset provider. The website
/// binary uses [`router`]; this entry point exists so static
/// serving rules are testable with a fake provider.
pub fn router_with_assets<R: NoteRepository + 'static>(
    service: Arc<NotesService<R>>,
    public_config: PublicConfig,
    readiness: Arc<dyn ReadinessCheck>,
    assets: Arc<dyn AssetProvider>,
) -> Router {
    let state = AppState {
        service,
        public_config,
        readiness,
        assets,
    };

    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready::<R>))
        .route("/api/config", get(get_config::<R>))
        .route(
            "/api/notes",
            post(notes::create_note::<R>).get(notes::list_notes::<R>),
        )
        .route(
            "/api/notes/{id}",
            get(notes::get_note::<R>)
                .put(notes::update_note::<R>)
                .delete(notes::delete_note::<R>),
        )
        // Unknown API paths are JSON 404s, never the SPA shell.
        .route("/api", any(api_not_found))
        .route("/api/{*rest}", any(api_not_found))
        // Compression for the API routes above only. Static files
        // are precompressed; stacking middleware on them would
        // double-compress. `route_layer` applies to the routes
        // registered so far, not the fallback added after it.
        .route_layer(CompressionLayer::new())
        .fallback(static_fallback::<R>)
        .with_state(state)
        .layer(middleware::from_fn(correlation_middleware))
}

/// The asset provider selected by the `embed-web` feature.
fn default_assets() -> Arc<dyn AssetProvider> {
    #[cfg(feature = "embed-web")]
    {
        Arc::new(embed::EmbeddedAssets)
    }
    #[cfg(not(feature = "embed-web"))]
    {
        Arc::new(NoAssets)
    }
}

/// `GET /health`: liveness. Always 200 while the process runs;
/// dependency health is `/ready`'s job.
async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

/// `GET /ready`: readiness. 200 when storage answers and no
/// migrations are pending, otherwise 503 problem+json. The
/// website observes; it never migrates on startup.
async fn ready<R: NoteRepository>(
    State(state): State<AppState<R>>,
    Extension(correlation): Extension<CorrelationId>,
) -> Result<Json<serde_json::Value>, ProblemResponse> {
    state
        .readiness
        .check()
        .await
        .map_err(|_| ProblemResponse::not_ready(correlation.0))?;
    Ok(Json(serde_json::json!({ "status": "ready" })))
}

/// `GET /api/config`: the allowlisted public configuration.
/// `no-cache` because it varies per deployment; the static
/// frontend fetches it at runtime.
async fn get_config<R: NoteRepository>(
    State(state): State<AppState<R>>,
) -> (HeaderMap, Json<PublicConfigDto>) {
    let mut headers = HeaderMap::new();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    (headers, Json(PublicConfigDto::from(&state.public_config)))
}

/// Unknown `/api/*` paths: 404 problem+json, never HTML.
async fn api_not_found(Extension(correlation): Extension<CorrelationId>) -> ProblemResponse {
    ProblemResponse::not_found(correlation.0)
}

/// Everything else: static web assets and the SPA shell.
async fn static_fallback<R: NoteRepository>(
    State(state): State<AppState<R>>,
    Extension(correlation): Extension<CorrelationId>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    static_files::serve(
        state.assets.as_ref(),
        &method,
        uri.path(),
        &headers,
        correlation.0,
    )
}
