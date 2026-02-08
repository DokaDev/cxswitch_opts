use std::collections::{VecDeque, HashMap};
use std::cell::RefCell;
use crate::task::{Task, State};
use crate::context::{Context, cx_switch};

pub struct Scheduler {
    /// Ready queue: Tasks waiting for CPU time.
    pub(crate) tasks: VecDeque<Box<Task>>,
    /// Blocked tasks: Tasks waiting for other tasks or events.
    /// Key: Task ID, Value: Task
    pub(crate) blocked_tasks: HashMap<u64, Box<Task>>,
    /// Currently running task.
    pub(crate) current: Option<Box<Task>>,
    /// Main context (Scheduler loop).
    pub(crate) main_ctx: Context,
    /// ID counter
    next_id: u64,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            tasks: VecDeque::new(),
            blocked_tasks: HashMap::new(),
            current: None,
            main_ctx: Context::empty(),
            next_id: 1,
        }
    }

    pub fn spawn(&mut self, entry: fn()) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        
        let task = Box::new(Task::new(id, entry, crate::task_exit));
        self.tasks.push_back(task);
        id
    }

    /// Try to find a mutable reference to a task by ID.
    /// It could be in `tasks` (Ready) or `blocked_tasks` (Waiting) or `current`.
    fn find_task_mut(&mut self, id: u64) -> Option<&mut Box<Task>> {
        if let Some(curr) = self.current.as_mut() {
            if curr.id == id {
                return Some(curr);
            }
        }
        
        if let Some(task) = self.blocked_tasks.get_mut(&id) {
            return Some(task);
        }

        // Linear search in ready queue (inefficient but works for POC)
        for task in self.tasks.iter_mut() {
            if task.id == id {
                return Some(task);
            }
        }
        
        None
    }

    /// Make the current task wait for `target_id`.
    pub fn join(&mut self, target_id: u64) {
        let current_ptr = self.current.as_mut().unwrap() as *mut Box<Task>;
        let current_id = unsafe { (*current_ptr).id };

        // 1. Check if target exists and is not terminated.
        // We need to find the target task to add ourselves to its waiters list.
        // Note: We cannot borrow `self` mutably twice (for current and target).
        // So we use a pointer trick or careful logic.
        
        // Simpler approach: 
        // We know 'current' is running. We move it to blocked.
        // BUT we need to register it to target's waiters FIRST.
        
        let target_exists_and_alive = self.find_task_mut(target_id).is_some();

        if target_exists_and_alive {
            // Re-borrow target to modify waiters
            let target = self.find_task_mut(target_id).unwrap();
            target.waiters.push(current_id);

            // 2. Block current task
            let mut current = self.current.take().unwrap();
            current.state = State::Waiting;
            self.blocked_tasks.insert(current.id, current);
            
            // 3. Switch to scheduler to run next task
            // We need to use the context from the task we just moved to blocked_tasks.
            let current_in_map = self.blocked_tasks.get_mut(&current_id).unwrap();
            unsafe {
                cx_switch(&mut current_in_map.ctx, &self.main_ctx);
            }
        } else {
            // Target is already dead or doesn't exist. Don't block.
            // Just return immediately.
        }
    }

    /// Called when a task exits. Wakes up all waiters.
    pub fn exit_current(&mut self) {
        if let Some(mut current) = self.current.take() {
            current.state = State::Terminated;
            
            // Wake up waiters
            for waiter_id in current.waiters.iter() {
                if let Some(mut waiter) = self.blocked_tasks.remove(waiter_id) {
                    waiter.state = State::Ready;
                    self.tasks.push_back(waiter);
                }
            }
            
            // Drop current task (freed)
            // Switch back to scheduler loop
            unsafe {
                cx_switch(&mut current.ctx, &self.main_ctx);
            }
        }
    }

    pub fn schedule(&mut self) {
        // If there's a running task that yielded (not blocked, not exited), put it back to ready.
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
                if !self.blocked_tasks.is_empty() {
                    panic!("Deadlock: All tasks are blocked!");
                }
                break; 
            }
            self.schedule();
        }
    }
}

thread_local! {
    pub static SCHEDULER: RefCell<Scheduler> = RefCell::new(Scheduler::new());
}

pub fn spawn(f: fn()) -> u64 {
    SCHEDULER.with(|s| s.borrow_mut().spawn(f))
}

pub fn run() {
    SCHEDULER.with(|s| s.borrow_mut().run());
}

pub fn yield_task() {
    SCHEDULER.with(|s| {
        let mut sched = s.borrow_mut();
        if let Some(current) = sched.current.as_mut() {
            unsafe {
                cx_switch(&mut current.ctx, &sched.main_ctx);
            }
        }
    });
}

pub fn join(target_id: u64) {
    SCHEDULER.with(|s| s.borrow_mut().join(target_id));
}