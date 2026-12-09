use axum::{
    Json, Router,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    routing::get,
};
use uuid::Uuid;

use crate::{
    error::AppError,
    services::{self, Project, ProjectInput},
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects", get(list).post(create))
        .route(
            "/api/projects/{id}",
            get(get_project).put(update).delete(remove),
        )
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<Project>>, AppError> {
    Ok(Json(services::list(&state).await?))
}

async fn get_project(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Project>, AppError> {
    let Path(id) =
        id.map_err(|_| AppError::Validation("Id projektu musi być poprawnym UUID.".into()))?;
    Ok(Json(services::get(&state, id).await?))
}

async fn create(
    State(state): State<AppState>,
    payload: Result<Json<ProjectInput>, JsonRejection>,
) -> Result<Json<Project>, AppError> {
    let Json(input) = payload
        .map_err(|_| AppError::Validation("Nieprawidłowy format danych projektu.".into()))?;
    Ok(Json(services::create(&state, input).await?))
}

async fn update(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
    payload: Result<Json<ProjectInput>, JsonRejection>,
) -> Result<Json<Project>, AppError> {
    let Path(id) =
        id.map_err(|_| AppError::Validation("Id projektu musi być poprawnym UUID.".into()))?;
    let Json(input) = payload
        .map_err(|_| AppError::Validation("Nieprawidłowy format danych projektu.".into()))?;
    Ok(Json(services::update(&state, id, input).await?))
}

async fn remove(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let Path(id) =
        id.map_err(|_| AppError::Validation("Id projektu musi być poprawnym UUID.".into()))?;
    services::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
