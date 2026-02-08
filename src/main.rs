use cx_switch_ops::{spawn, run, yield_task};

fn task_worker() {
    println!("worker: start");
    for i in 0..3 {
        println!("worker: working {}", i);
        yield_task();
    }
    println!("worker: done");
}

fn task_main() {
    println!("main_task: spawning worker");
    let handle = spawn(task_worker);
    
    println!("main_task: doing own work");
    yield_task();
    
    println!("main_task: waiting for worker (join)");
    handle.join(); // This should block main_task until task_worker finishes
    
    println!("main_task: worker finished, resuming");
}

fn main() {
    println!("runtime init");
    
    spawn(task_main);
    
    println!("runtime run");
    run();
    
    println!("runtime done");
}
