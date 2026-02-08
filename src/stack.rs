use std::ptr;
use libc::{mmap, mprotect, munmap, MAP_ANON, MAP_PRIVATE, PROT_NONE, PROT_READ, PROT_WRITE};

const PAGE_SIZE: usize = 16 * 1024;
const STACK_SIZE: usize = 1024 * 1024;

pub struct Stack {
    ptr: *mut libc::c_void,
    size: usize,
}

impl Stack {
    /// Allocates a 1MB stack with a 16KB guard page at the bottom.
    pub fn allocate() -> Self {
        unsafe {
            let ptr = mmap(
                ptr::null_mut(),
                STACK_SIZE,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANON,
                -1,
                0,
            );

            if ptr == libc::MAP_FAILED {
                panic!("mmap failed");
            }

            // set guard page to trigger SIGSEGV on stack overflow
            if mprotect(ptr, PAGE_SIZE, PROT_NONE) != 0 {
                munmap(ptr, STACK_SIZE);
                panic!("mprotect failed");
            }

            Self { ptr, size: STACK_SIZE }
        }
    }

    pub fn top(&self) -> *mut u8 {
        unsafe {
            // arm64 stack grows down
            (self.ptr as *mut u8).add(self.size)
        }
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        unsafe {
            munmap(self.ptr, self.size);
        }
    }
}

unsafe impl Send for Stack {}
unsafe impl Sync for Stack {}
