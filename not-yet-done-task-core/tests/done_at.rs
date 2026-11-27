//! When a task was done: stamped as it is marked done, cleared as it is
//! opened again, and left alone by every other change.

use std::sync::Arc;

use sea_orm::{ConnectionTrait, Database, DbBackend, Schema};
use shaku::HasComponent;
use uuid::Uuid;

use not_yet_done_task_core::entity::task::{self, TaskStatus};
use not_yet_done_task_core::entity::{global_tag, task_global_tag, task_project, tracking};
use not_yet_done_task_core::entity::{project, project_tag, task_project_tag};
use not_yet_done_task_core::module::TaskDomainModule;
use not_yet_done_task_core::repository::{
    ProjectRepositoryImpl, ProjectRepositoryImplParameters, TagRepositoryImpl,
    TagRepositoryImplParameters, TaskOp, TaskRepository, TaskRepositoryImpl,
    TaskRepositoryImplParameters, TrackingRepositoryImpl, TrackingRepositoryImplParameters,
};

struct Fixture {
    repo: Arc<dyn TaskRepository>,
}

async fn setup() -> Fixture {
    let db = Database::connect("sqlite::memory:")
        .await
        .expect("in-memory SQLite");
    let schema = Schema::new(DbBackend::Sqlite);
    for stmt in [
        schema.create_table_from_entity(task::Entity),
        schema.create_table_from_entity(tracking::Entity),
        schema.create_table_from_entity(project::Entity),
        schema.create_table_from_entity(task_project::Entity),
        schema.create_table_from_entity(global_tag::Entity),
        schema.create_table_from_entity(task_global_tag::Entity),
        schema.create_table_from_entity(project_tag::Entity),
        schema.create_table_from_entity(task_project_tag::Entity),
    ] {
        db.execute(&stmt).await.expect("create table");
    }
    let module = TaskDomainModule::builder()
        .with_component_parameters::<TaskRepositoryImpl>(TaskRepositoryImplParameters {
            db: Some(db.clone()),
        })
        .with_component_parameters::<ProjectRepositoryImpl>(ProjectRepositoryImplParameters {
            db: Some(db.clone()),
        })
        .with_component_parameters::<TagRepositoryImpl>(TagRepositoryImplParameters {
            db: Some(db.clone()),
        })
        .with_component_parameters::<TrackingRepositoryImpl>(TrackingRepositoryImplParameters {
            db: Some(db.clone()),
        })
        .build();
    Fixture {
        repo: module.resolve(),
    }
}

impl Fixture {
    async fn task(&self, status: Option<TaskStatus>) -> task::Model {
        self.repo
            .insert("Water the plants".into(), None, status, None)
            .await
            .unwrap()
    }

    async fn update(
        &self,
        id: Uuid,
        status: Option<TaskStatus>,
        priority: Option<i32>,
    ) -> task::Model {
        self.repo
            .update_task(id, None, status, priority, None, None)
            .await
            .unwrap()
    }
}

#[tokio::test]
async fn done_is_stamped_kept_through_an_edit_and_cleared_on_reopening() {
    let f = setup().await;
    let open = f.task(None).await;
    assert_eq!(open.done_at, None);

    let done = f.update(open.id, Some(TaskStatus::Done), None).await;
    let stamped = done.done_at.expect("stamped as it is done");
    assert_eq!(stamped, done.updated_at);

    let edited = f.update(open.id, None, Some(5)).await;
    assert_eq!(edited.done_at, Some(stamped), "an edit leaves it alone");
    let again = f.update(open.id, Some(TaskStatus::Done), None).await;
    assert_eq!(again.done_at, Some(stamped), "done again is done since then");

    let reopened = f.update(open.id, Some(TaskStatus::Todo), None).await;
    assert_eq!(reopened.done_at, None);
}

#[tokio::test]
async fn a_cancelled_task_was_never_done() {
    let f = setup().await;
    let done = f.task(Some(TaskStatus::Done)).await;
    let cancelled = f.update(done.id, Some(TaskStatus::Cancelled), None).await;
    assert_eq!(cancelled.done_at, None);
}

#[tokio::test]
async fn a_task_made_done_is_stamped_on_every_path() {
    let f = setup().await;
    assert!(f.task(Some(TaskStatus::Done)).await.done_at.is_some());

    let open = f.task(None).await;
    let made = f
        .repo
        .apply_batch(vec![
            TaskOp::Insert {
                description: "Sweep the yard".into(),
                parent_id: None,
                status: TaskStatus::Done,
                priority: 0,
            },
            TaskOp::Update {
                id: open.id,
                description: None,
                status: Some(TaskStatus::Done),
                priority: None,
                parent_id: None,
                deleted: None,
            },
        ])
        .await
        .unwrap();
    assert!(made.iter().all(|task| task.done_at.is_some()), "{made:#?}");
}
