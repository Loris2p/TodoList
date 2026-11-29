use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
};
use mongodb::bson::{DateTime, oid::ObjectId};
use serde::Deserialize;
use tower_http::trace::TraceLayer;
use utoipa::{IntoParams, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    db::TaskRepository,
    dtos::{CreateTaskDTO, ErrorResponseDTO, TaskResponseDTO, UpdateTaskDTO},
    errors::Result,
    task::{Task, TaskStatus},
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "TodoList Microservice API",
        version = "0.1.0",
        description = "API REST de gestion de tâches (Rust + Axum + MongoDB)"
    ),
    paths(
        health,
        ready,
        create_task,
        get_all_tasks,
        get_task,
        update_task,
        delete_task
    ),
    components(schemas(
        TaskStatus,
        CreateTaskDTO,
        UpdateTaskDTO,
        TaskResponseDTO,
        ErrorResponseDTO
    )),
    tags(
        (name = "tasks", description = "Opérations CRUD sur les tâches"),
        (name = "health", description = "Vérification de l'état du service")
    )
)]
pub struct ApiDoc;

#[derive(Deserialize, IntoParams)]
pub struct TaskQuery {
    /// Filtre exact par nom de tâche
    pub name: Option<String>,
    /// Filtre par statut (EnCours, Finie, Annulee — insensible à la casse)
    pub status: Option<String>,
}

pub fn router(repo: TaskRepository) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/health/ready", get(ready))
        .route("/tasks", get(get_all_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(TraceLayer::new_for_http())
        .with_state(repo)
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Service opérationnel")
    )
)]
pub async fn health() -> StatusCode {
    StatusCode::OK
}

#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "health",
    responses(
        (status = 200, description = "Service prêt (MongoDB joignable)"),
        (status = 503, description = "Service indisponible (MongoDB injoignable)", body = ErrorResponseDTO)
    )
)]
pub async fn ready(State(repo): State<TaskRepository>) -> impl IntoResponse {
    match repo.ping().await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(err) => {
            tracing::error!("Readiness check échoué : {err}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorResponseDTO {
                    error: "base de données indisponible".to_string(),
                }),
            )
                .into_response()
        }
    }
}

#[utoipa::path(
    post,
    path = "/tasks",
    tag = "tasks",
    request_body = CreateTaskDTO,
    responses(
        (status = 201, description = "Tâche créée", body = TaskResponseDTO),
        (status = 400, description = "Données invalides (nom vide ou date dans le passé)", body = ErrorResponseDTO)
    )
)]
pub async fn create_task(
    State(repo): State<TaskRepository>,
    Json(dto): Json<CreateTaskDTO>,
) -> Result<impl IntoResponse> {
    let task = Task::try_from(dto)?;
    let res = repo.create(task).await?;
    Ok((StatusCode::CREATED, Json(TaskResponseDTO::from(res))))
}

#[utoipa::path(
    get,
    path = "/tasks",
    tag = "tasks",
    params(TaskQuery),
    responses(
        (status = 200, description = "Liste des tâches", body = [TaskResponseDTO]),
        (status = 400, description = "Statut de filtre invalide", body = ErrorResponseDTO)
    )
)]
pub async fn get_all_tasks(
    State(repo): State<TaskRepository>,
    Query(query): Query<TaskQuery>,
) -> Result<impl IntoResponse> {
    let tasks = match (query.name, query.status) {
        (Some(name), _) => repo.find_by_name(&name).await?,
        (None, Some(status)) => {
            let status = TaskStatus::try_from(status)?;
            repo.find_by_status(status).await?
        }
        (None, None) => repo.find_all().await?,
    };
    let res = tasks
        .into_iter()
        .map(TaskResponseDTO::from)
        .collect::<Vec<_>>();
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/tasks/{id}",
    tag = "tasks",
    params(
        ("id" = String, Path, description = "Identifiant MongoDB (ObjectId hexadécimal)")
    ),
    responses(
        (status = 200, description = "Tâche trouvée", body = TaskResponseDTO),
        (status = 400, description = "Identifiant invalide", body = ErrorResponseDTO),
        (status = 404, description = "Tâche introuvable", body = ErrorResponseDTO)
    )
)]
pub async fn get_task(
    State(repo): State<TaskRepository>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse> {
    let oid = ObjectId::parse_str(&id)?;
    let task = repo.find_by_id(oid).await?;
    Ok(Json(TaskResponseDTO::from(task)))
}

#[utoipa::path(
    patch,
    path = "/tasks/{id}",
    tag = "tasks",
    params(
        ("id" = String, Path, description = "Identifiant MongoDB (ObjectId hexadécimal)")
    ),
    request_body = UpdateTaskDTO,
    responses(
        (status = 200, description = "Tâche mise à jour", body = TaskResponseDTO),
        (status = 400, description = "Données ou identifiant invalides", body = ErrorResponseDTO),
        (status = 404, description = "Tâche introuvable", body = ErrorResponseDTO)
    )
)]
pub async fn update_task(
    State(repo): State<TaskRepository>,
    Path(id): Path<String>,
    Json(dto): Json<UpdateTaskDTO>,
) -> Result<impl IntoResponse> {
    let oid = ObjectId::parse_str(&id)?;
    let mut task = repo.find_by_id(oid).await?;

    if let Some(name) = dto.name {
        task.set_name(name)?;
    }
    if let Some(status) = dto.status {
        task.status = status;
    }
    if let Some(date_str) = dto.date {
        let date = DateTime::parse_rfc3339_str(&date_str)?;
        task.set_date(date)?;
    }
    if let Some(description) = dto.description {
        task.description = Some(description);
    }

    let updated = repo.update(oid, &task).await?;
    Ok(Json(TaskResponseDTO::from(updated)))
}

#[utoipa::path(
    delete,
    path = "/tasks/{id}",
    tag = "tasks",
    params(
        ("id" = String, Path, description = "Identifiant MongoDB (ObjectId hexadécimal)")
    ),
    responses(
        (status = 204, description = "Tâche supprimée"),
        (status = 400, description = "Identifiant invalide", body = ErrorResponseDTO),
        (status = 404, description = "Tâche introuvable", body = ErrorResponseDTO)
    )
)]
pub async fn delete_task(
    State(repo): State<TaskRepository>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse> {
    let oid = ObjectId::parse_str(&id)?;
    repo.delete(oid).await?;
    Ok(StatusCode::NO_CONTENT)
}
