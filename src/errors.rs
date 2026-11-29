use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use std::env;

pub type Result<T> = std::result::Result<T, AppErrors>;

#[derive(Debug, thiserror::Error)]
pub enum AppErrors {
    #[error("erreur d'entrée sortie : {0}")]
    Io(#[from] std::io::Error),
    #[error("erreur MongoDB : {0}")]
    MongoError(#[from] mongodb::error::Error),
    #[error("erreur .env : {0}")]
    VarErrors(#[from] env::VarError),
    #[error("erreur date dans le passé : {0}")]
    DateInPast(String),
    #[error("erreur nom invalide : {0}")]
    InvalidName(String),
    #[error("erreur tache introuvable : {0}")]
    NotFound(String),
    #[error("erreur status de tache incorect : {0}")]
    InvalidStatus(String),
    #[error("erreur de conversion de la DateTime : {0}")]
    MongoDateError(#[from] mongodb::bson::datetime::Error),
    #[error("erreur bson : {0}")]
    BsonError(#[from] mongodb::bson::ser::Error),
    #[error("erreur id incorect {0}")]
    InvalidId(#[from] mongodb::bson::oid::Error),
}
impl IntoResponse for AppErrors {
    fn into_response(self) -> Response {
        let internal_error_message = "erreur interne du serveur".to_string();
        let (status, message): (StatusCode, String) = match self {
            AppErrors::MongoError(_)
            | AppErrors::VarErrors(_)
            | AppErrors::BsonError(_)
            | AppErrors::Io(_) => {
                tracing::error!("Erreur interne : {self}");
                (StatusCode::INTERNAL_SERVER_ERROR, internal_error_message)
            }
            AppErrors::DateInPast(s) => (StatusCode::BAD_REQUEST, s),
            AppErrors::InvalidName(s) => (StatusCode::BAD_REQUEST, s),
            AppErrors::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            AppErrors::InvalidStatus(s) => (StatusCode::BAD_REQUEST, s),
            AppErrors::MongoDateError(error) => (StatusCode::BAD_REQUEST, error.to_string()),
            AppErrors::InvalidId(error) => (StatusCode::BAD_REQUEST, error.to_string()),
        };
        (status, Json(json!({"error":message}))).into_response()
    }
}
