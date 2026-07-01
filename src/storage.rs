use crate::models::{Task, TaskStatus};
use core::task;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

pub type TaskStorage = Arc<RwLock<HashMap<String, Task>>>;

pub fn create_storage() -> TaskStorage {
    Arc::new(RwLock::new(HashMap::new()))
}

pub async fn create_task(
    storage: &TaskStorage,
    title: String,
    description: Option<String>,
    status: TaskStatus,
) -> Task {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let task = Task {
        id: id.clone(),
        title,
        description,
        status,
        created_at: now.clone(),
        update_at: now,
    };

    let mut storage = storage.write().await;
    storage.insert(id.clone(), task.clone());

    task
}

pub async fn get_task(storage: &TaskStorage, id: &str) -> Option<Task> {
    let storage = storage.read().await;
    storage.get(id).cloned()
}

pub async fn list_tasks(
    storage: &TaskStorage,
    offset: u32,
    limit: u32,
) -> (Vec<Task>, u64) {
    let storage = storage.read().await;
    let tasks: Vec<Task> = storage.values().cloned().collect();
    let total = tasks.len() as u64;

    let paginated: Vec<Task> = tasks
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();

    (paginated, total)
}

pub async fn update_task(
    storage: &TaskStorage,
    id: &str,
    title: Option<String>,
    description: Option<String>,
    status: Option<TaskStatus>
) -> Option<Task> {
    let mut storage = storage.write().await;

    if let Some(task) = storage.get_mut(id) {
        if let Some(title) = title {
            task.title = title;
        }

        if let Some(desc) = description {
            task.description = Some(desc);
        }

        if let Some(status) = status {
            task.status = status;
        }

        task.update_at = chrono::Utc::now().to_rfc3339();
        Some(task.clone())
    } else {
        None
    }
}


pub async fn delete_task(storage: &TaskStorage, id: &str) -> bool {
    let mut storage = storage.write().await;

    storage.remove(id).is_some()
}