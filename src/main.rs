use cx_switch_ops::{Task, Runtime, context::Context};
use std::ptr;

static mut RUNTIME_PTR: *mut Runtime = ptr::null_mut();
static mut TASK_CTX_PTR: *mut Context = ptr::null_mut();

fn task_entry() {
    println!("task start");
    
    let mut my_save_ctx = Context::empty();
    
    println!("task yielding");
    unsafe {
        if !RUNTIME_PTR.is_null() {
            TASK_CTX_PTR = &mut my_save_ctx;
            (*RUNTIME_PTR).switch_to(&mut (*RUNTIME_PTR).main_ctx);
        }
    }
    
    println!("task resume");
    unsafe {
        if !RUNTIME_PTR.is_null() {
            (*RUNTIME_PTR).switch_to(&mut (*RUNTIME_PTR).main_ctx);
        }
    }
}

fn main() {
    println!("runtime init");
    
    let mut runtime = Runtime::new();
    let mut task = Task::new(task_entry);
    
    unsafe { RUNTIME_PTR = &mut runtime; }
    
    println!("runtime switch -> task");
    runtime.switch_to(&mut task.ctx);
    
    println!("runtime resume -> task");
    unsafe {
        if !TASK_CTX_PTR.is_null() {
            runtime.switch_to(TASK_CTX_PTR);
        }
    }
    
    println!("runtime done");
}