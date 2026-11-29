use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
};
use mongodb::bson::{DateTime, oid::ObjectId};
use serde::Deserialize;

use crate::{
    db::TaskRepository,
    dtos::{CreateTaskDTO, TaskResponseDTO, UpdateTaskDTO},
    errors::{AppErrors, Result},
    task::{Task, TaskStatus},
};

#[derive(Deserialize)]
pub struct TaskQuery {
    pub name: Option<String>,
    pub status: Option<String>,
}

pub fn router(repo: TaskRepository) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/tasks", get(get_all_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .with_state(repo)
}

pub async fn health() -> StatusCode {
    StatusCode::OK
}

pub async fn create_task(
    State(repo): State<TaskRepository>,
    Json(dto): Json<CreateTaskDTO>,
) -> Result<impl IntoResponse> {
    let task = Task::try_from(dto)?;
    let res = repo.create(task).await?;
    Ok((StatusCode::CREATED, Json(TaskResponseDTO::from(res))))
}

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

pub async fn get_task(
    State(repo): State<TaskRepository>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse> {
    let oid = ObjectId::parse_str(&id)?;
    let task = repo.find_by_id(oid).await?;
    Ok(Json(TaskResponseDTO::from(task)))
}

pub async fn update_task(
    State(repo): State<TaskRepository>,
    Path(id): Path<String>,
    Json(dto): Json<UpdateTaskDTO>,
) -> Result<impl IntoResponse> {
    let oid = ObjectId::parse_str(&id)?;
    let mut task = repo.find_by_id(oid).await?;

    if let Some(name) = dto.name {
        task.name = Task::validate_name(name)?;
    }
    if let Some(status) = dto.status {
        task.status = status;
    }
    if let Some(date_str) = dto.date {
        let date = DateTime::parse_rfc3339_str(&date_str)?;
        let now = DateTime::now();
        if date < now {
            return Err(AppErrors::DateInPast(format!(
                "date {date} avant la date actuelle {now}"
            )));
        }
        task.date = date;
    }
    if let Some(description) = dto.description {
        task.description = Some(description);
    }

    let updated = repo.update(oid, &task).await?;
    Ok(Json(TaskResponseDTO::from(updated)))
}

pub async fn delete_task(
    State(repo): State<TaskRepository>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse> {
    let oid = ObjectId::parse_str(&id)?;
    repo.delete(oid).await?;
    Ok(StatusCode::NO_CONTENT)
}
