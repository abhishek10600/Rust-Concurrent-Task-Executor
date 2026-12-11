mod executor;
mod task;

use std::time::{Duration, Instant};
use task::Task;

fn main() {
    let tasks = vec![
        Task::new(1, "process_image", Duration::from_secs(5)),
        Task::new(2, "generate_report", Duration::from_secs(2)),
        Task::new(3, "send_email", Duration::from_secs(4)),
    ];

    println!("Tasks: ");

    for task in &tasks {
        println!("Task: {:?}", task);
    }

    let start_time = Instant::now();

    let mut handles = Vec::new();

    for task in tasks {
        let handle = executor::execute(task);
        handles.push(handle);
    }

    println!("All task have been spawned!");

    let mut results = Vec::new();

    for handle in handles {
        match handle.join() {
            Ok(result) => results.push(result),
            Err(error) => {
                eprintln!("Thread panicked: {:?}", error);
            }
        }
    }

    let total_time = start_time.elapsed();

    println!("Result Summary:");

    for result in &results {
        println!("{:?}", result);
    }

    println!("\nSuccessfully completed: {}", results.len());

    println!("Total Time Take: {:?}", total_time);
}
