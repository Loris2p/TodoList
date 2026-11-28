use crate::errors::{AppErrors, Result};
use mongodb::bson::{DateTime, oid::ObjectId};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TaskStatus {
    EnCours,
    Finie,
    Annulee,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    id: Option<ObjectId>,
    name: String,
    status: TaskStatus,
    date: DateTime,
    description: Option<String>,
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
    pub fn new(
        name: impl Into<String>,
        date: DateTime,
        description: impl Into<Option<String>>,
    ) -> Result<Self> {
        let name = Self::validate_name(name)?;
        let now = DateTime::now();
        if date < now {
            return Err(AppErrors::DateInPast(format!(
                "date {date} avant la date actuelle {now}"
            )));
        }
        Ok(Self {
            id: None,
            name: name.into(),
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
            name: name,
            status: TaskStatus::EnCours,
            date,
            description: description.into(),
        })
    }
    pub fn print(&self) {
        //let j = serde_json::to_string_pretty(self)?;
    }
}
