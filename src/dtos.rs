use mongodb::bson::DateTime;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    errors::AppErrors,
    task::{Task, TaskStatus},
};

#[derive(Deserialize, ToSchema)]
pub struct CreateTaskDTO {
    #[schema(example = "Faire les courses")]
    pub name: String,
    #[schema(example = "2027-01-15T10:00:00Z")]
    pub date: Option<String>,
    #[schema(example = "Acheter du lait et du pain")]
    pub description: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateTaskDTO {
    #[schema(example = "Faire les courses (urgent)")]
    pub name: Option<String>,
    pub status: Option<TaskStatus>,
    #[schema(example = "2027-01-16T14:00:00Z")]
    pub date: Option<String>,
    #[schema(example = "Ne pas oublier les œufs")]
    pub description: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct TaskResponseDTO {
    #[schema(example = "65f1a2b3c4d5e6f7a8b9c0d1")]
    pub id: String,
    #[schema(example = "Faire les courses")]
    pub name: String,
    pub status: TaskStatus,
    #[schema(example = "2027-01-15 10:00:00.0 +00:00:00")]
    pub date: String,
    #[schema(example = "Acheter du lait et du pain")]
    pub description: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorResponseDTO {
    #[schema(example = "nom de tâche vide")]
    pub error: String,
}

impl TryFrom<CreateTaskDTO> for Task {
    type Error = AppErrors;

    fn try_from(value: CreateTaskDTO) -> Result<Self, Self::Error> {
        match value.date {
            Some(d) => {
                let date = DateTime::parse_rfc3339_str(d)?;
                Task::new(value.name, date, value.description)
            }
            None => Task::now(value.name, value.description),
        }
    }
}
impl From<Task> for TaskResponseDTO {
    fn from(value: Task) -> Self {
        Self {
            id: value.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: value.name,
            status: value.status,
            date: value.date.to_string(),
            description: value.description,
        }
    }
}
