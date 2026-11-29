use crate::errors::{AppErrors, Result};
use mongodb::bson::{DateTime, oid::ObjectId};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub enum TaskStatus {
    EnCours,
    Finie,
    Annulee,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub status: TaskStatus,
    pub date: DateTime,
    pub description: Option<String>,
}
impl Task {
    fn validate_name(name: impl Into<String>) -> Result<String> {
        let name = name.into();
        if name.trim().is_empty() {
            Err(AppErrors::InvalidName("nom de tâche vide".into()))
        } else {
            Ok(name.trim().to_string())
        }
    }
    fn validate_date(date: DateTime) -> Result<DateTime> {
        let now = DateTime::now();
        if date < now {
            Err(AppErrors::DateInPast(format!(
                "date {date} avant la date actuelle {now}"
            )))
        } else {
            Ok(date)
        }
    }
    pub fn set_name(&mut self, name: impl Into<String>) -> Result<()> {
        self.name = Self::validate_name(name)?;
        Ok(())
    }
    pub fn set_date(&mut self, date: DateTime) -> Result<()> {
        self.date = Self::validate_date(date)?;
        Ok(())
    }
    pub fn new(
        name: impl Into<String>,
        date: DateTime,
        description: impl Into<Option<String>>,
    ) -> Result<Self> {
        let name = Self::validate_name(name)?;
        let date = Self::validate_date(date)?;
        Ok(Self {
            id: None,
            name,
            date,
            status: TaskStatus::EnCours,
            description: description.into(),
        })
    }
    pub fn now(name: impl Into<String>, description: impl Into<Option<String>>) -> Result<Self> {
        let name = Self::validate_name(name)?;
        let date = DateTime::now();
        Ok(Self {
            id: None,
            name,
            status: TaskStatus::EnCours,
            date,
            description: description.into(),
        })
    }
}
impl TryFrom<String> for TaskStatus {
    type Error = AppErrors;

    fn try_from(value: String) -> Result<TaskStatus> {
        let v = value.to_ascii_uppercase();
        match v.as_ref() {
            "ENCOURS" => Ok(TaskStatus::EnCours),
            "FINIE" => Ok(TaskStatus::Finie),
            "ANNULEE" => Ok(TaskStatus::Annulee),
            _ => Err(AppErrors::InvalidStatus(
                "status de task inconnu".to_string(),
            )),
        }
    }
}
