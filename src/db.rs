use futures_util::TryStreamExt;
use mongodb::{
    Database,
    bson::{self, doc, oid::ObjectId},
    options::ReturnDocument,
};
use std::env;

use crate::{
    errors::{AppErrors, Result},
    task::{Task, TaskStatus},
};

pub async fn connect() -> Result<Database> {
    let client = mongodb::Client::with_uri_str(env::var("MONGODB_URI")?).await?;
    let db = client.database(&env::var("MONGODB_DB_NAME")?);
    db.run_command(mongodb::bson::doc! {"ping" :1}).await?;
    tracing::info!("Connexion à MongoDB établie");
    Ok(db)
}
#[derive(Clone)]
pub struct TaskRepository {
    db: Database,
    collection: mongodb::Collection<Task>,
}

impl TaskRepository {
    pub fn new(db: &Database) -> Self {
        Self {
            db: db.clone(),
            collection: db.collection::<Task>("tasks"),
        }
    }
    pub async fn ping(&self) -> Result<()> {
        self.db.run_command(doc! { "ping": 1 }).await?;
        Ok(())
    }
    pub async fn create(&self, mut task: Task) -> Result<Task> {
        let res = self
            .collection
            .insert_one(&task)
            .await?
            .inserted_id
            .as_object_id();
        task.id = res;
        Ok(task)
    }
    pub async fn find_filtered(
        &self,
        name: Option<&str>,
        status: Option<TaskStatus>,
    ) -> Result<Vec<Task>> {
        let mut filter = doc! {};
        if let Some(name) = name {
            filter.insert("name", name);
        }
        if let Some(status) = status {
            filter.insert("status", bson::to_bson(&status)?);
        }
        Ok(self.collection.find(filter).await?.try_collect().await?)
    }
    pub async fn find_all(&self) -> Result<Vec<Task>> {
        self.find_filtered(None, None).await
    }
    pub async fn find_by_id(&self, id: ObjectId) -> Result<Task> {
        self.collection
            .find_one(doc! {"_id":id})
            .await?
            .ok_or_else(|| AppErrors::NotFound("aucune tâche avec cet identifiant trouvé".into()))
    }
    pub async fn update(&self, id: ObjectId, task: &Task) -> Result<Task> {
        self.collection
            .find_one_and_replace(doc! {"_id":id}, task)
            .return_document(ReturnDocument::After)
            .await?
            .ok_or_else(|| AppErrors::NotFound("aucune entrée modifiée".into()))
    }
    pub async fn delete(&self, id: ObjectId) -> Result<()> {
        let res = self.collection.delete_one(doc! {"_id":id}).await?;
        if res.deleted_count == 0 {
            Err(AppErrors::NotFound(
                "aucun document n'a été supprimé".into(),
            ))
        } else {
            Ok(())
        }
    }
    pub async fn find_by_name(&self, name: &str) -> Result<Vec<Task>> {
        self.find_filtered(Some(name), None).await
    }
    pub async fn find_by_status(&self, status: TaskStatus) -> Result<Vec<Task>> {
        self.find_filtered(None, Some(status)).await
    }
}
