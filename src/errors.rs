use std::env;

pub type Result<T> = std::result::Result<T, AppErrors>;

#[derive(Debug, thiserror::Error)]
pub enum AppErrors {
    //#[error("erreur d'entrée sortie : {0}")]
    //Io(#[from] std::io::Error),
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
}
