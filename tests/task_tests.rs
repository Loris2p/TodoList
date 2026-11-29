use mongodb::bson::DateTime;
use TodoList::{
    errors::AppErrors,
    task::{Task, TaskStatus},
};

fn future_date(offset_ms: i64) -> DateTime {
    DateTime::from_millis(DateTime::now().timestamp_millis() + offset_ms)
}

fn past_date(offset_ms: i64) -> DateTime {
    DateTime::from_millis(DateTime::now().timestamp_millis() - offset_ms)
}

#[test]
fn create_task_in_future_succeeds_and_trims_name() {
    let date = future_date(60_000);
    let task = Task::new("  Faire les courses  ", date, Some("Lait et pain".into()))
        .expect("une tâche dans le futur doit être valide");

    assert!(task.id.is_none());
    assert_eq!(task.name, "Faire les courses");
    assert_eq!(task.status, TaskStatus::EnCours);
    assert_eq!(task.date, date);
    assert_eq!(task.description.as_deref(), Some("Lait et pain"));
}

#[test]
fn create_task_in_past_fails() {
    let res = Task::new("Tâche passée", past_date(60_000), None);
    assert!(matches!(res, Err(AppErrors::DateInPast(_))));
}

#[test]
fn create_task_with_empty_or_whitespace_name_fails() {
    assert!(matches!(
        Task::new("", future_date(60_000), None),
        Err(AppErrors::InvalidName(_))
    ));
    assert!(matches!(
        Task::new("   \t\n  ", future_date(60_000), None),
        Err(AppErrors::InvalidName(_))
    ));
    assert!(matches!(
        Task::now("   ", None),
        Err(AppErrors::InvalidName(_))
    ));
}

#[test]
fn create_task_now_without_description_succeeds() {
    let task = Task::now("Appeler le médecin", None).expect("Task::now doit réussir");

    assert!(task.id.is_none());
    assert_eq!(task.name, "Appeler le médecin");
    assert_eq!(task.status, TaskStatus::EnCours);
    assert!(task.description.is_none());
}

#[test]
fn set_name_validates_and_preserves_state_on_error() {
    let mut task = Task::now("Initial", None).unwrap();

    assert!(matches!(
        task.set_name("   "),
        Err(AppErrors::InvalidName(_))
    ));
    assert_eq!(task.name, "Initial");

    task.set_name("  Nouveau nom  ").unwrap();
    assert_eq!(task.name, "Nouveau nom");
}

#[test]
fn set_date_validates_and_preserves_state_on_error() {
    let mut task = Task::now("Initial", None).unwrap();
    let original_date = task.date;

    assert!(matches!(
        task.set_date(past_date(60_000)),
        Err(AppErrors::DateInPast(_))
    ));
    assert_eq!(task.date, original_date);

    let new_date = future_date(120_000);
    task.set_date(new_date).unwrap();
    assert_eq!(task.date, new_date);
}

#[test]
fn task_status_try_from_is_case_insensitive_and_rejects_unknown() {
    assert_eq!(
        TaskStatus::try_from("encours".to_string()).unwrap(),
        TaskStatus::EnCours
    );
    assert_eq!(
        TaskStatus::try_from("Finie".to_string()).unwrap(),
        TaskStatus::Finie
    );
    assert_eq!(
        TaskStatus::try_from("ANNULEE".to_string()).unwrap(),
        TaskStatus::Annulee
    );
    assert!(matches!(
        TaskStatus::try_from("inconnu".to_string()),
        Err(AppErrors::InvalidStatus(_))
    ));
}
