use crate::task::{Task, TaskResult, TaskStatus};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Instant;

pub fn execute(task: Task, sender: Sender<TaskResult>) -> thread::JoinHandle<()> {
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

        let result = TaskResult::new(
            task.id(),
            task.name(),
            TaskStatus::Completed,
            execution_time,
        );

        if let Err(error) = sender.send(result) {
            eprintln!("Failed to send task result: {}", error);
        }
    })
}
