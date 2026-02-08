use std::ptr;
use libc::{mmap, mprotect, munmap, MAP_ANON, MAP_PRIVATE, PROT_NONE, PROT_READ, PROT_WRITE};

/// Memory Page Size for macOS arm64 (16KB)
const PAGE_SIZE: usize = 16 * 1024;
/// Default Stack Size: 1MB (including guard page)
const STACK_SIZE: usize = 1024 * 1024;

pub struct Stack {
    ptr: *mut libc::c_void,
    size: usize,
}

impl Stack {
    /// Allocates a new stack with a guard page at the bottom (lowest address).
    /// Layout: [Guard Page (PROT_NONE)] [Stack Memory (PROT_READ | PROT_WRITE)]
    pub fn allocate() -> Self {
        unsafe {
            // Allocate memory via mmap
            let ptr = mmap(
                ptr::null_mut(),
                STACK_SIZE,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANON,
                -1,
                0,
            );

            if ptr == libc::MAP_FAILED {
                panic!("Failed to allocate stack memory");
            }

            // Protect the first page (bottom of stack) as a guard page
            if mprotect(ptr, PAGE_SIZE, PROT_NONE) != 0 {
                munmap(ptr, STACK_SIZE);
                panic!("Failed to set guard page");
            }

            Self { ptr, size: STACK_SIZE }
        }
    }

    /// Returns the top of the stack (highest address), aligned for ARM64.
    /// ARM64 stack must be 16-byte aligned.
    pub fn top(&self) -> *mut u8 {
        unsafe {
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
