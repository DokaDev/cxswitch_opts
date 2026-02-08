use std::collections::VecDeque;
use std::cell::RefCell;
use crate::task::{Task, State};
use crate::context::{Context, cx_switch};

pub struct Scheduler {
    pub(crate) tasks: VecDeque<Box<Task>>,
    pub(crate) current: Option<Box<Task>>,
    pub(crate) main_ctx: Context,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            tasks: VecDeque::new(),
            current: None,
            main_ctx: Context::empty(),
        }
    }

    pub fn spawn(&mut self, entry: fn()) {
        let id = self.tasks.len() as u64 + 1;
        let task = Box::new(Task::new(id, entry, crate::task_exit));
        self.tasks.push_back(task);
    }

    /// Central scheduler: switches between main and tasks.
    pub fn schedule(&mut self) {
        if let Some(mut prev) = self.current.take() {
            if prev.state == State::Running {
                prev.state = State::Ready;
                self.tasks.push_back(prev);
            }
        }

        if let Some(mut next) = self.tasks.pop_front() {
            next.state = State::Running;
            let next_ptr = &mut next.ctx as *mut Context;
            self.current = Some(next);
            
            unsafe {
                cx_switch(&mut self.main_ctx, next_ptr);
            }
        }
    }

    pub fn run(&mut self) {
        while !self.tasks.is_empty() || self.current.is_some() {
            if self.current.is_none() && self.tasks.is_empty() { 
                break; 
            }
            self.schedule();
        }
    }
}

thread_local! {
    pub static SCHEDULER: RefCell<Scheduler> = RefCell::new(Scheduler::new());
}

pub fn spawn(f: fn()) {
    SCHEDULER.with(|s| s.borrow_mut().spawn(f));
}

pub fn run() {
    SCHEDULER.with(|s| s.borrow_mut().run());
}

pub fn yield_task() {
    SCHEDULER.with(|s| {
        let mut sched = s.borrow_mut();
        if let Some(current) = sched.current.as_mut() {
            unsafe {
                // save task state and return to scheduler loop
                cx_switch(&mut current.ctx, &sched.main_ctx);
            }
        }
    });
}
