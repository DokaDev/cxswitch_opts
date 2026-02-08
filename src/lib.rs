pub mod stack;
pub mod context;
pub mod task;
pub mod scheduler;

pub use scheduler::{spawn, run, yield_task};
use crate::scheduler::SCHEDULER;
use crate::task::State;
use crate::context::cx_switch;

pub(crate) fn task_exit() {
    println!("task exited");
    
    SCHEDULER.with(|s| {
        let mut sched = s.borrow_mut();
        if let Some(current) = sched.current.as_mut() {
            current.state = State::Terminated;
            unsafe {
                cx_switch(&mut current.ctx, &sched.main_ctx);
            }
        }
    });
    
    panic!("unreachable");
}