use axum::{
    Json, Router,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    routing::{get, post},
};
use uuid::Uuid;

use crate::{
    domain::{Cabinet, ModuleParameters},
    error::AppError,
    services::{self, Project, ProjectInput},
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects", get(list).post(create))
        .route("/api/modules", get(list_modules))
        .route("/api/modules/{module_id}/generate", post(generate_module))
        .route("/api/cut-list/preview", post(preview_cut_list))
        .route(
            "/api/projects/{id}",
            get(get_project).put(update).delete(remove),
        )
        .route("/api/projects/{id}/cut-list", get(project_cut_list))
}

async fn list_modules() -> Json<Vec<crate::domain::ModuleMetadata>> {
    Json(services::module_catalog())
}

async fn generate_module(
    Path(module_id): Path<String>,
    payload: Result<Json<ModuleParameters>, JsonRejection>,
) -> Result<Json<Cabinet>, AppError> {
    let Json(parameters) =
        payload.map_err(|_| AppError::Validation("Nieprawidłowe parametry modułu.".into()))?;
    Ok(Json(services::generate_module_configuration(
        &module_id, parameters,
    )?))
}

async fn preview_cut_list(
    payload: Result<Json<Cabinet>, JsonRejection>,
) -> Result<Json<crate::domain::CutList>, AppError> {
    let Json(cabinet) =
        payload.map_err(|_| AppError::Validation("Nieprawidłowa konfiguracja zabudowy.".into()))?;
    Ok(Json(services::preview_cut_list(cabinet)?))
}

async fn project_cut_list(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<crate::domain::CutList>, AppError> {
    let Path(id) =
        id.map_err(|_| AppError::Validation("Id projektu musi być poprawnym UUID.".into()))?;
    Ok(Json(services::project_cut_list(&state, id).await?))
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
