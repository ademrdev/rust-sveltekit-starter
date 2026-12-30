//! Notes HTTP handlers (example slice) and the JSON extractor
//! that renders body failures as problem responses.

use application::NoteRepository;
use axum::Json;
use axum::extract::{FromRequest, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use domain::{NewNote, NoteBody, NoteId, NoteTitle};

use crate::AppState;
use crate::auth::AuthenticatedActor;
use crate::correlation::CorrelationId;
use crate::dto::{CreateNoteRequest, FieldErrorDto, NoteDto, UpdateNoteRequest};
use crate::problem::{ProblemResponse, field_error};

/// JSON body extractor whose rejections are problem responses.
///
/// Axum's default `Json` rejection is plain text; the API contract
/// is one error shape, so every failure mode is mapped here:
/// malformed JSON is 400 `bad_request`, well-formed JSON that does
/// not fit the DTO is 422 `validation_failed`, and a missing JSON
/// content type is 415 `unsupported_media_type`.
#[derive(Debug)]
pub struct ApiJson<T>(pub T);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ProblemResponse;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let correlation_id = CorrelationId::from_extensions(request.extensions()).0;
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(match rejection.status() {
                StatusCode::UNPROCESSABLE_ENTITY => ProblemResponse::validation(
                    vec![FieldErrorDto {
                        field: "body".to_owned(),
                        message: rejection.body_text(),
                    }],
                    correlation_id,
                ),
                StatusCode::UNSUPPORTED_MEDIA_TYPE => {
                    ProblemResponse::unsupported_media_type(correlation_id)
                }
                _ => ProblemResponse::bad_request(rejection.body_text(), correlation_id),
            }),
        }
    }
}

/// Validates raw title/body into a [`NewNote`], collecting every
/// field error at once so a form can highlight all problems in one
/// round trip.
fn validate_input(
    title: String,
    body: String,
    correlation_id: String,
) -> Result<NewNote, ProblemResponse> {
    let title = NoteTitle::new(title);
    let body = NoteBody::new(body);
    match (title, body) {
        (Ok(title), Ok(body)) => Ok(NewNote::from_parts(title, body)),
        (title, body) => {
            let mut errors = Vec::new();
            if let Err(error) = title {
                errors.push(field_error(&error));
            }
            if let Err(error) = body {
                errors.push(field_error(&error));
            }
            Err(ProblemResponse::validation(errors, correlation_id))
        }
    }
}

/// Parses a path id. An unparsable or non-positive id names no
/// note, so it is a 404 rather than a validation error.
fn parse_id(raw: &str, correlation_id: String) -> Result<NoteId, ProblemResponse> {
    raw.parse::<i64>()
        .ok()
        .and_then(|value| NoteId::new(value).ok())
        .ok_or_else(|| ProblemResponse::not_found(correlation_id))
}

/// `POST /api/notes`: creates a note, 201 with `Location`.
///
/// # Errors
///
/// 422 `validation_failed` with field errors, or a mapped
/// application error.
pub async fn create_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    ApiJson(request): ApiJson<CreateNoteRequest>,
) -> Result<(StatusCode, HeaderMap, Json<NoteDto>), ProblemResponse> {
    let input = validate_input(request.title, request.body, correlation.0.clone())?;
    let note = state
        .service
        .create_note(&actor, input)
        .await
        .map_err(|error| ProblemResponse::from_application_error(error, correlation.0))?;
    let mut headers = HeaderMap::new();
    if let Ok(location) = HeaderValue::from_str(&format!("/api/notes/{}", note.id)) {
        headers.insert(header::LOCATION, location);
    }
    Ok((StatusCode::CREATED, headers, Json(NoteDto::from(&note))))
}

/// `GET /api/notes`: lists notes, newest first.
///
/// # Errors
///
/// A mapped application error (500 `internal` on storage failure).
pub async fn list_notes<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
) -> Result<Json<Vec<NoteDto>>, ProblemResponse> {
    let notes = state
        .service
        .list_notes(&actor)
        .await
        .map_err(|error| ProblemResponse::from_application_error(error, correlation.0))?;
    Ok(Json(notes.iter().map(NoteDto::from).collect()))
}

/// `GET /api/notes/{id}`: fetches one note.
///
/// # Errors
///
/// 404 `not_found` when the note does not exist.
pub async fn get_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    Path(id): Path<String>,
) -> Result<Json<NoteDto>, ProblemResponse> {
    let id = parse_id(&id, correlation.0.clone())?;
    let note = state
        .service
        .get_note(&actor, id)
        .await
        .map_err(|error| ProblemResponse::from_application_error(error, correlation.0))?;
    Ok(Json(NoteDto::from(&note)))
}

/// `PUT /api/notes/{id}`: replaces a note's title and body.
///
/// # Errors
///
/// 422 `validation_failed` with field errors, 404 `not_found`
/// when the note does not exist, or a mapped application error.
pub async fn update_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    Path(id): Path<String>,
    ApiJson(request): ApiJson<UpdateNoteRequest>,
) -> Result<Json<NoteDto>, ProblemResponse> {
    let id = parse_id(&id, correlation.0.clone())?;
    let input = validate_input(request.title, request.body, correlation.0.clone())?;
    let note = state
        .service
        .update_note(&actor, id, input)
        .await
        .map_err(|error| ProblemResponse::from_application_error(error, correlation.0))?;
    Ok(Json(NoteDto::from(&note)))
}

/// `DELETE /api/notes/{id}`: deletes a note, 204 on success.
///
/// # Errors
///
/// 404 `not_found` when the note does not exist.
pub async fn delete_note<R: NoteRepository>(
    State(state): State<AppState<R>>,
    AuthenticatedActor(actor): AuthenticatedActor,
    axum::Extension(correlation): axum::Extension<CorrelationId>,
    Path(id): Path<String>,
) -> Result<StatusCode, ProblemResponse> {
    let id = parse_id(&id, correlation.0.clone())?;
    state
        .service
        .delete_note(&actor, id)
        .await
        .map_err(|error| ProblemResponse::from_application_error(error, correlation.0))?;
    Ok(StatusCode::NO_CONTENT)
}
