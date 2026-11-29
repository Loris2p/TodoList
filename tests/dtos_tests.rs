use mongodb::bson::{DateTime, oid::ObjectId};
use TodoList::{
    dtos::{CreateTaskDTO, TaskResponseDTO},
    errors::AppErrors,
    task::{Task, TaskStatus},
};

#[test]
fn create_dto_without_date_uses_now() {
    let dto = CreateTaskDTO {
        name: "Tâche immédiate".into(),
        date: None,
        description: Some("Détails".into()),
    };

    let task = Task::try_from(dto).expect("la conversion DTO -> Task doit réussir");
    assert_eq!(task.name, "Tâche immédiate");
    assert_eq!(task.status, TaskStatus::EnCours);
    assert_eq!(task.description.as_deref(), Some("Détails"));
}

#[test]
fn create_dto_with_future_rfc3339_date_succeeds() {
    let future = DateTime::from_millis(DateTime::now().timestamp_millis() + 3_600_000);
    let date_str = future.try_to_rfc3339_string().unwrap();

    let dto = CreateTaskDTO {
        name: "Tâche planifiée".into(),
        date: Some(date_str),
        description: None,
    };

    let task = Task::try_from(dto).expect("une date RFC 3339 future doit passer");
    assert_eq!(task.name, "Tâche planifiée");
    assert_eq!(task.date, future);
}

#[test]
fn create_dto_with_past_date_fails() {
    let dto = CreateTaskDTO {
        name: "Tâche passée".into(),
        date: Some("2020-01-01T00:00:00Z".into()),
        description: None,
    };

    assert!(matches!(Task::try_from(dto), Err(AppErrors::DateInPast(_))));
}

#[test]
fn create_dto_with_invalid_date_format_fails() {
    let dto = CreateTaskDTO {
        name: "Mauvaise date".into(),
        date: Some("pas-une-date".into()),
        description: None,
    };

    assert!(matches!(
        Task::try_from(dto),
        Err(AppErrors::MongoDateError(_))
    ));
}

#[test]
fn task_to_response_dto_formats_id_as_hex() {
    let oid = ObjectId::new();
    let mut task = Task::now("Réponse API", Some("desc".into())).unwrap();
    task.id = Some(oid);

    let response = TaskResponseDTO::from(task);
    assert_eq!(response.id, oid.to_hex());
    assert_eq!(response.name, "Réponse API");
    assert_eq!(response.status, TaskStatus::EnCours);
    assert_eq!(response.description.as_deref(), Some("desc"));
}
