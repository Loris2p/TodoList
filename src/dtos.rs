use mongodb::bson::DateTime;
use serde::{Deserialize, Serialize};

use crate::{
    errors::AppErrors,
    task::{Task, TaskStatus},
};
#[derive(Deserialize)]
pub struct CreateTaskDTO {
    pub name: String,
    pub date: Option<String>,
    pub description: Option<String>,
}
#[derive(Deserialize)]
pub struct UpdateTaskDTO {
    pub id: String,
    pub name: Option<String>,
    pub status: Option<TaskStatus>,
    pub date: Option<String>,
    pub description: Option<String>,
}
#[derive(Serialize)]
pub struct TaskResponseDTO {
    pub id: String,
    pub name: String,
    pub status: TaskStatus,
    pub date: String,
    pub description: Option<String>,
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
