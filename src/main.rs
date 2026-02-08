use cx_switch_ops::{spawn, run, yield_task};

fn task_a() {
    println!("task a start");
    println!("task a working");
    yield_task();
    println!("task a back");
    println!("task a finishing");
}

fn task_b() {
    println!("task b start");
    println!("task b working");
    yield_task();
    println!("task b back");
    println!("task b finishing");
}

fn task_c() {
    println!("task c start");
    for i in 0..3 {
        println!("task c loop {}", i);
        yield_task();
    }
    println!("task c finishing");
}

fn main() {
    println!("runtime init scheduler");
    
    spawn(task_a);
    spawn(task_b);
    spawn(task_c);
    
    println!("runtime run tasks");
    run();
    
    println!("runtime done");
}