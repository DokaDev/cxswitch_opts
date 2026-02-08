pub mod stack;
pub mod context;
pub mod task;
pub mod scheduler;

pub use scheduler::{run, yield_task};
use crate::scheduler::SCHEDULER;

/// Handle to a spawned task, allows joining.
pub struct JoinHandle {
    id: u64,
}

impl JoinHandle {
    pub fn join(self) {
        crate::scheduler::join(self.id);
    }
}

pub fn spawn(f: fn()) -> JoinHandle {
    let id = crate::scheduler::spawn(f);
    JoinHandle { id }
}

pub(crate) fn task_exit() {
    println!("task exited");
    
    SCHEDULER.with(|s| {
        let mut sched = s.borrow_mut();
        sched.exit_current();
    });
    
    // Should never be reached as exit_current switches context
    panic!("unreachable");
}
