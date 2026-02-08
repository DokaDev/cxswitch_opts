use core::arch::asm;

#[derive(Debug, Default)]
#[repr(C, align(16))]
pub struct Context {
    // x19-x30, sp, x18, and padding (128 bytes)
    pub regs: [u64; 16], 
}

impl Context {
    pub fn empty() -> Self {
        Self { regs: [0; 16] }
    }

    pub fn init(&mut self, entry: fn(), stack_top: *mut u8, exit: fn()) {
        // sp and fp alignment (16-byte)
        self.regs[12] = stack_top as u64; 
        self.regs[10] = stack_top as u64;
        
        // bootstrap: jump to task_start with entry and exit in callee-saved regs
        self.regs[11] = task_start as *const () as u64; // LR
        self.regs[0] = entry as *const () as u64;       // x19
        self.regs[1] = exit as *const () as u64;        // x20
    }
}

/// Sets up the initial execution environment for a new task.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn task_start() {
    unsafe {
        asm!(
            "mov x30, x20", // lr = exit_trampoline
            "blr x19",      // call task_entry
            "br x20",       // safety net
            options(noreturn)
        );
    }
}

/// Standard ARM64 context switch (AAPCS64 compliant)
#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn cx_switch(old: *mut Context, new: *const Context) {
    unsafe {
        asm!(
            // save callee-saved regs
            "stp x19, x20, [x0, #0]",
            "stp x21, x22, [x0, #16]",
            "stp x23, x24, [x0, #32]",
            "stp x25, x26, [x0, #48]",
            "stp x27, x28, [x0, #64]",
            "stp x29, x30, [x0, #80]",
            "mov x10, sp",
            "str x10, [x0, #96]",
            "str x18, [x0, #104]", // platform register

            // load new context
            "ldp x19, x20, [x1, #0]",
            "ldp x21, x22, [x1, #16]",
            "ldp x23, x24, [x1, #32]",
            "ldp x25, x26, [x1, #48]",
            "ldp x27, x28, [x1, #64]",
            "ldp x29, x30, [x1, #80]",
            "ldr x10, [x1, #96]",
            "mov sp, x10",
            "ldr x18, [x1, #104]",

            "ret",
            in("x0") old,
            in("x1") new,
            out("x10") _,
        );
    }
}
