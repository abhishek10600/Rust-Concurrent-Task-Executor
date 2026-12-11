use crate::task::{Task, TaskResult, TaskStatus};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

pub fn execute(task: Task, completed_tasks: Arc<Mutex<usize>>) -> thread::JoinHandle<TaskResult> {
    thread::spawn(move || {
        println!(
            "Thread {:?} executing task {}: {}",
            thread::current().id(),
            task.id(),
            task.name()
        );

        let start_time = Instant::now();

        thread::sleep(task.duration());

        let execution_time = start_time.elapsed();

        {
            let mut counter = completed_tasks.lock().unwrap();
            *counter += 1;

            println!("Task {} completed. Total completed {}", task.id(), *counter);
        }

        TaskResult::new(
            task.id(),
            task.name(),
            TaskStatus::Completed,
            execution_time,
        )
    })
}
