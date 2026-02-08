use crate::context::Context;
use crate::stack::Stack;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum State {
    Ready,
    Running,
    Terminated,
}

pub struct Task {
    pub id: u64,
    pub state: State,
    pub ctx: Context,
    pub stack: Stack,
}

impl Task {
    pub fn new(id: u64, entry: fn(), exit: fn()) -> Self {
        let stack = Stack::allocate();
        let mut ctx = Context::empty();
        ctx.init(entry, stack.top(), exit);

        Self {
            id,
            state: State::Ready,
            ctx,
            stack,
        }
    }
}