use crate::task::{Task, TaskResult, TaskStatus};
use std::thread;
use std::time::Instant;

pub fn execute(task: Task) -> thread::JoinHandle<TaskResult> {
    thread::spawn(move || {
        println!(
            "Thread {:?} executing task {}: {}",
            thread::current().id(),
            task.id(),
            task.name()
        );

        let start_time = Instant::now();

        thread::sleep(task.duration());

        println!(
            "Thread: {:?} completed. Executed task {}: {}",
            thread::current().id(),
            task.id(),
            task.name()
        );

        let execution_time = start_time.elapsed();

        TaskResult::new(
            task.id(),
            task.name(),
            TaskStatus::Completed,
            execution_time,
        )
    })
}
