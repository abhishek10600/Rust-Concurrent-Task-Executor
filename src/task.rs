use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Task {
    id: u64,
    name: String,
    duration: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Pending,
    Completed,
    Failed,
}

#[derive(Debug, Clone)]
pub struct TaskResult {
    task_id: u64,
    task_name: String,
    status: TaskStatus,
    execution_time: Duration,
}

impl Task {
    pub fn new(id: u64, name: &str, duration: Duration) -> Task {
        Task {
            id,
            name: name.to_string(),
            duration,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }
}

impl TaskResult {
    pub fn new(
        task_id: u64,
        task_name: &str,
        status: TaskStatus,
        execution_time: Duration,
    ) -> TaskResult {
        TaskResult {
            task_id,
            task_name: task_name.to_string(),
            status,
            execution_time,
        }
    }
}
