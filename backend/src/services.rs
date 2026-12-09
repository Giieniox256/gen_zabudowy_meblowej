use uuid::Uuid;

use crate::{domain::Cabinet, error::AppError, state::AppState};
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
            let cabinet = serde_json::from_value(row.cabinet)?;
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
    let cabinet = serde_json::from_value(row.cabinet)?;
    Ok(Project {
        id: row.id,
        name: row.name,
        cabinet,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

#[tracing::instrument(skip(state, input))]
pub async fn create(state: &AppState, input: ProjectInput) -> Result<Project, AppError> {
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
        cabinet: serde_json::from_value(row.cabinet)?,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

#[tracing::instrument(skip(state, input))]
pub async fn update(state: &AppState, id: Uuid, input: ProjectInput) -> Result<Project, AppError> {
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
        cabinet: serde_json::from_value(row.cabinet)?,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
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
    use crate::domain::{Content, Segment};

    #[test]
    fn validates_project_names() {
        let input = ProjectInput {
            name: " ".into(),
            cabinet: Cabinet {
                width: 1000,
                height: 2000,
                depth: 500,
                panel_thickness: 18,
                front_gap: 2,
                root: Segment::Leaf {
                    id: Uuid::new_v4(),
                    content: Content::Empty,
                    count: 0,
                    front: false,
                },
            },
        };
        assert!(validate_input(&input).is_err());
    }
}
