use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json
};

use tracing::{info, error};
use validator::Validate;
use crate::{error::{AppError, AppResult}, storage::create_task};
use crate::models::{
    CreateTask, UpdateTask, Task, PaginationParams, PaginatedResponse
};

use crate::storage::{
    TaskStorage, create_storage, 
    get_task, list_tasks, update_task, delete_task
};

pub async fn create_task_handler(
    State(storage): State<TaskStorage>,
    Json(payload): Json<CreateTask>,
) -> AppResult<Json<Task>> {
    info!("Creating task {}", payload.title);

    payload.validate()?;
     let status = payload.status.unwrap_or(crate::models::TaskStatus::Todo);
     let task = create_task(
        &storage, 
        payload.title, 
        payload.description, 
        status
    ).await;

    info!("Task created with ID: {}", task.id);

    Ok(Json(task))
}

pub async fn get_task_handler(
    State(storage): State<TaskStorage>,
    Path(id): Path<String>,

) -> AppResult<Json<Task>> {
    info!("Fetching task: {}", id);

    match get_task(&storage, &id).await {
        Some(task) => {
            info!("Task {} found ", id);
            Ok(Json(task))
        }
        None => {
            error!("Task {} not found", id);
            Err(AppError::NotFound { resource: "Task".to_string(), id })
        }
    }
}

pub async fn list_task_handler(
    State(storage): State<TaskStorage>,
    Query(pagination): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<Task>>> {
    info!("Listing tasks - page: {}, limit: {}", pagination.page, pagination.limit);

    pagination.validate()?;

    let offset = pagination.offset();
    let (tasks, total) = list_tasks(&storage, offset, pagination.limit).await;

    Ok(Json((
        PaginatedResponse::new(
            tasks, 
            pagination.page, 
            pagination.limit, 
            total)
    )))
}

pub async fn update_task_handler(
    State(storage): State<TaskStorage>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTask>,
) -> AppResult<Json<Task>> {
    info!("Updating task: {}", id);

    if let Some(ref title) = payload.title {
        if title.is_empty() {
            return Err(AppError::ValidationError(
                validator::ValidationErrors::new()
            ));
        }
    }

    match update_task(&storage, &id, payload.title, payload.description, payload.status).await {
        Some(task) => {
            info!("Task {} updated", id);
            Ok(Json(task))
        }
        None => {
            error!("Task {} not found", id);
            Err(AppError::NotFound { resource: "Task".to_string(), id })
        }
    }
}

pub async fn delete_task_handler (
    State(storage): State<TaskStorage>,
    Path(id): Path<String>
) -> AppResult<StatusCode> {
    info!("Deleting task: {} ", id);

    if delete_task(&storage, &id).await {
        info!("Task {} deleted", id);
        Ok(StatusCode::NO_CONTENT)
    } else {
        error!("Task {} not found", id);
        Err(AppError::NotFound { resource: "Task".to_string(), id })
    }
}