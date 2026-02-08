pub mod stack;
pub mod context;

use crate::stack::Stack;
use crate::context::{Context, cx_switch};

pub struct Task {
    pub ctx: Context,
    _stack: Stack,
}

impl Task {
    pub fn new(entry: fn()) -> Self {
        let stack = Stack::allocate();
        let mut ctx = Context::empty();
        ctx.init(entry, stack.top());
        
        Self {
            ctx,
            _stack: stack,
        }
    }
}

pub struct Runtime {
    pub main_ctx: Context,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            main_ctx: Context::empty(),
        }
    }

    /// Switches to the given context and saves current state in main_ctx.
    pub fn switch_to(&mut self, target: *mut Context) {
        unsafe {
            cx_switch(&mut self.main_ctx, target);
        }
    }
}