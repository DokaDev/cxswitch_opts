use core::arch::asm;

#[derive(Debug, Default)]
#[repr(C, align(16))]
pub struct Context {
    // x19-x30, sp, x18 (platform), and some padding. Total 16 x 8 = 128 bytes.
    pub regs: [u64; 16], 
}

impl Context {
    pub fn empty() -> Self {
        Self { regs: [0; 16] }
    }

    pub fn init(&mut self, entry: fn(), stack_top: *mut u8) {
        self.regs[12] = stack_top as u64; // SP
        self.regs[11] = entry as u64;     // LR (x30)
        self.regs[10] = stack_top as u64; // FP (x29)
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn cx_switch(old: *mut Context, new: *const Context) {
    unsafe {
        asm!(
            // Save callee-saved + special registers
            "stp x19, x20, [x0, #0]",
            "stp x21, x22, [x0, #16]",
            "stp x23, x24, [x0, #32]",
            "stp x25, x26, [x0, #48]",
            "stp x27, x28, [x0, #64]",
            "stp x29, x30, [x0, #80]",
            "mov x10, sp",
            "str x10, [x0, #96]",
            "str x18, [x0, #104]", // Save x18 (Platform register)

            // Load new state
            "ldp x19, x20, [x1, #0]",
            "ldp x21, x22, [x1, #16]",
            "ldp x23, x24, [x1, #32]",
            "ldp x25, x26, [x1, #48]",
            "ldp x27, x28, [x1, #64]",
            "ldp x29, x30, [x1, #80]",
            "ldr x10, [x1, #96]",
            "mov sp, x10",
            "ldr x18, [x1, #104]", // Restore x18

            "ret",
            in("x0") old,
            in("x1") new,
            out("x10") _,
        );
    }
}