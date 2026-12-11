use uuid::Uuid;

use crate::{
    domain::{Cabinet, CutList, ModuleParameters, generate_cut_list, generate_module, modules},
    error::AppError,
    state::AppState,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInput {
    pub name: String,
    pub cabinet: Cabinet,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub cabinet: Cabinet,
    pub created_at: String,
    pub updated_at: String,
}

fn validate_input(input: &ProjectInput) -> Result<(), AppError> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(AppError::Validation(
            "Nazwa projektu musi mieć od 1 do 100 znaków.".into(),
        ));
    }
    input.cabinet.validate()
}

fn decode_cabinet(value: serde_json::Value) -> Result<Cabinet, AppError> {
    let mut cabinet: Cabinet = serde_json::from_value(value)?;
    cabinet.migrate_legacy()?;
    Ok(cabinet)
}

#[tracing::instrument(skip(state))]
pub async fn list(state: &AppState) -> Result<Vec<Project>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT id, name, cabinet, created_at::text AS "created_at!", updated_at::text AS "updated_at!"
           FROM projects ORDER BY updated_at DESC"#
    )
    .fetch_all(&state.pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            let cabinet = decode_cabinet(row.cabinet)?;
            Ok(Project {
                id: row.id,
                name: row.name,
                cabinet,
                created_at: row.created_at,
                updated_at: row.updated_at,
            })
        })
        .collect()
}

#[tracing::instrument(skip(state))]
pub async fn get(state: &AppState, id: Uuid) -> Result<Project, AppError> {
    let row = sqlx::query!(
        r#"SELECT id, name, cabinet, created_at::text AS "created_at!", updated_at::text AS "updated_at!"
           FROM projects WHERE id = $1"#,
        id
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    let cabinet = decode_cabinet(row.cabinet)?;
    Ok(Project {
        id: row.id,
        name: row.name,
        cabinet,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

#[tracing::instrument(skip(state, input))]
pub async fn create(state: &AppState, mut input: ProjectInput) -> Result<Project, AppError> {
    input.cabinet.migrate_legacy()?;
    validate_input(&input)?;
    let name = input.name.trim();
    let cabinet = serde_json::to_value(&input.cabinet)?;
    let row = sqlx::query!(
        r#"INSERT INTO projects (name, cabinet)
           VALUES ($1, $2)
           RETURNING id, name, cabinet, created_at::text AS "created_at!", updated_at::text AS "updated_at!""#,
        name,
        cabinet
    )
    .fetch_one(&state.pool)
    .await?;
    Ok(Project {
        id: row.id,
        name: row.name,
        cabinet: decode_cabinet(row.cabinet)?,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

#[tracing::instrument(skip(state, input))]
pub async fn update(
    state: &AppState,
    id: Uuid,
    mut input: ProjectInput,
) -> Result<Project, AppError> {
    input.cabinet.migrate_legacy()?;
    validate_input(&input)?;
    let cabinet = serde_json::to_value(&input.cabinet)?;
    let row = sqlx::query!(
        r#"UPDATE projects SET name = $2, cabinet = $3, updated_at = now()
           WHERE id = $1
           RETURNING id, name, cabinet, created_at::text AS "created_at!", updated_at::text AS "updated_at!""#,
        id,
        input.name.trim(),
        cabinet
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Project {
        id: row.id,
        name: row.name,
        cabinet: decode_cabinet(row.cabinet)?,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

pub fn module_catalog() -> Vec<crate::domain::ModuleMetadata> {
    modules()
}

pub fn generate_module_configuration(
    module_id: &str,
    parameters: ModuleParameters,
) -> Result<Cabinet, AppError> {
    generate_module(module_id, parameters)
}

pub fn preview_cut_list(mut cabinet: Cabinet) -> Result<CutList, AppError> {
    cabinet.migrate_legacy()?;
    cabinet.validate()?;
    Ok(generate_cut_list(&cabinet))
}

#[tracing::instrument(skip(state))]
pub async fn project_cut_list(state: &AppState, id: Uuid) -> Result<CutList, AppError> {
    let project = get(state, id).await?;
    preview_cut_list(project.cabinet)
}

#[tracing::instrument(skip(state))]
pub async fn delete(state: &AppState, id: Uuid) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM projects WHERE id = $1", id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CabinetBox, Content, Segment};

    #[test]
    fn validates_project_names() {
        let input = ProjectInput {
            name: " ".into(),
            cabinet: Cabinet {
                schema_version: 5,
                material: "Płyta meblowa".into(),
                edge_overrides: Default::default(),
                plinth_height_mm: 100,
                left_filler_mm: None,
                right_filler_mm: None,
                top_filler_mm: None,
                boxes: vec![CabinetBox {
                    id: Uuid::new_v4(),
                    name: "BOX 1".into(),
                    width: 1000,
                    height: 2000,
                    depth: 500,
                    panel_thickness: 18,
                    front_gap: 2,
                    stacked_on_box_id: None,
                    carcass_join: Default::default(),
                    root: Segment::Leaf {
                        id: Uuid::new_v4(),
                        content: Content::Empty,
                        count: 0,
                        front: false,
                        drawer_system: Default::default(),
                        drawer_side_height: "H100".into(),
                        drawer_runner_length_mm: 500,
                    },
                }],
            },
        };
        assert!(validate_input(&input).is_err());
    }
}
