use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use cabinet_api::{
    api,
    domain::{Cabinet, CabinetBox, Content, Segment},
    services::{Project, ProjectInput},
    state::AppState,
};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

#[tokio::test]
async fn malformed_project_id_is_rejected_before_database_access() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://forma:forma@127.0.0.1/forma")
        .unwrap();
    let app: Router = api::routes().with_state(AppState { pool });
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/projects/not-a-uuid")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let error: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(error["error"]["code"], "invalid_project");
}

#[tokio::test]
async fn invalid_cabinet_is_rejected_before_database_access() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://forma:forma@127.0.0.1/forma")
        .unwrap();
    let app: Router = api::routes().with_state(AppState { pool });
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Nieprawidłowy","cabinet":{"width":1,"height":2000,"depth":500,"panelThickness":18,"frontGap":2,"root":{"type":"leaf","id":"60c83157-b20e-4912-9fb0-c905d40b5e3a","content":"empty","count":0,"front":false}}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn malformed_json_is_returned_using_the_api_error_shape() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://forma:forma@127.0.0.1/forma")
        .unwrap();
    let app: Router = api::routes().with_state(AppState { pool });
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects")
                .header("content-type", "application/json")
                .body(Body::from("{"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let error: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(error["error"]["code"], "invalid_project");
}

#[tokio::test]
async fn module_catalog_generation_and_cut_list_preview_work_without_database_access() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://forma:forma@127.0.0.1/forma")
        .unwrap();
    let app: Router = api::routes().with_state(AppState { pool });

    let catalog = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/modules")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(catalog.status(), StatusCode::OK);
    let catalog: serde_json::Value =
        serde_json::from_slice(&to_bytes(catalog.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(catalog.as_array().map(Vec::len), Some(5));
    assert!(
        catalog[0]["parameters"]
            .as_array()
            .is_some_and(|parameters| !parameters.is_empty())
    );

    let generated = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/modules/mixed/generate")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"width":1200,"height":2100,"depth":550,"panelThickness":18,"frontGap":2,"shelfCount":3,"drawerCount":4}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(generated.status(), StatusCode::OK);
    let generated: serde_json::Value =
        serde_json::from_slice(&to_bytes(generated.into_body(), usize::MAX).await.unwrap())
            .unwrap();
    assert_eq!(generated["schemaVersion"], 5);
    assert_eq!(generated["plinthHeightMm"], 100);
    assert!(generated["leftFillerMm"].is_null());
    assert_eq!(
        generated["boxes"]
            .as_array()
            .and_then(|boxes| boxes.first())
            .and_then(|box_value| box_value["root"]["dimensionMm"].as_u64()),
        Some(573)
    );

    let preview = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/cut-list/preview")
                .header("content-type", "application/json")
                .body(Body::from(generated.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(preview.status(), StatusCode::OK);
    let preview: serde_json::Value =
        serde_json::from_slice(&to_bytes(preview.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(
        preview["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );
    assert!(preview["edgeSummary"].is_array());
    assert!(
        preview["items"][0]["memberIds"]
            .as_array()
            .is_some_and(|ids| !ids.is_empty())
    );
}

#[tokio::test]
#[ignore = "requires TEST_DATABASE_URL pointing to a disposable PostgreSQL database"]
async fn project_crud_round_trip_with_test_database() {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .expect("set TEST_DATABASE_URL to run the Postgres CRUD integration test");
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    let app: Router = api::routes().with_state(AppState { pool });
    let input = ProjectInput {
        name: format!("Test {}", Uuid::new_v4()),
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
                width: 1200,
                height: 2100,
                depth: 550,
                panel_thickness: 18,
                front_gap: 2,
                stacked_on_box_id: None,
                carcass_join: Default::default(),
                root: Segment::Leaf {
                    id: Uuid::new_v4(),
                    content: Content::Shelves,
                    count: 2,
                    front: true,
                    drawer_system: Default::default(),
                    drawer_side_height: "H100".into(),
                    drawer_runner_length_mm: 500,
                },
            }],
        },
    };

    let created = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&input).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let created: Project =
        serde_json::from_slice(&to_bytes(created.into_body(), usize::MAX).await.unwrap()).unwrap();

    let fetched = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/projects/{}", created.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fetched.status(), StatusCode::OK);
    let fetched: Project =
        serde_json::from_slice(&to_bytes(fetched.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(fetched.id, created.id);

    let cut_list = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/projects/{}/cut-list", created.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cut_list.status(), StatusCode::OK);
    let cut_list: serde_json::Value =
        serde_json::from_slice(&to_bytes(cut_list.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert!(
        cut_list["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );

    let update = ProjectInput {
        name: "Updated integration project".into(),
        cabinet: input.cabinet,
    };
    let updated = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/projects/{}", created.id))
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&update).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(updated.status(), StatusCode::OK);
    let updated: Project =
        serde_json::from_slice(&to_bytes(updated.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(updated.name, "Updated integration project");

    let deleted = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/projects/{}", created.id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
    assert!(
        to_bytes(deleted.into_body(), usize::MAX)
            .await
            .unwrap()
            .is_empty()
    );
}
