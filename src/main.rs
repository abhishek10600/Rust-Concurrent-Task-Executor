mod executor;
mod task;

use std::sync::mpsc;

use std::time::{Duration, Instant};
use task::Task;

fn main() {
    let tasks = vec![
        Task::new(1, "process_image", Duration::from_secs(5)),
        Task::new(2, "generate_report", Duration::from_secs(2)),
        Task::new(3, "send_email", Duration::from_secs(4)),
    ];

    println!("Starting Concurrent Task Runner");
    println!("Total tasks: {}\n", tasks.len());

    for task in &tasks {
        println!("Task: {:?}", task);
    }

    let start_time = Instant::now();

    let (sender, receiver) = mpsc::channel();

    let mut handles = Vec::new();

    for task in tasks {
        let worker_handle = sender.clone();
        let handle = executor::execute(task, worker_handle);
        handles.push(handle);
    }

    drop(sender);

    println!("All task have been spawned!");

    let mut results = Vec::new();

    for result in receiver {
        println!("Received result for task {:?}", result);

        results.push(result);
    }

    for handle in handles {
        if let Err(error) = handle.join() {
            eprintln!("A worker thread panicked: {:?}", error);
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
