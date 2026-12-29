//! Locks that must not be held by another thread while `fork` copies the address space.
//!
//! The child only gets a copy of the forking thread. A lock that some other thread held at the
//! moment of the copy would therefore stay locked in the child forever, and the child would hang
//! the first time it needs it, usually before it even gets to `exec`. For the same reason the file
//! table, which is tracked both here and in the kernel, is copied under the same locks.

use core::{cell::SyncUnsafeCell, mem};

use syscall::error::Result;

use crate::{
    DYNAMIC_PROC_INFO, FILETABLE,
    signal::{SIGACTIONS_LOCK, tmp_disable_signals},
};

/// Allows the allocator, which this crate does not control, to take part in `fork`.
#[derive(Clone, Copy)]
pub struct AllocatorHooks {
    /// Called in the parent, before the address space is copied. No allocation will be made until
    /// `unlock` has been called.
    pub lock: unsafe fn(),
    /// Called in both the parent and the child, after the address space has been copied.
    pub unlock: unsafe fn(),
}

static ALLOCATOR_HOOKS: SyncUnsafeCell<Option<AllocatorHooks>> = SyncUnsafeCell::new(None);

/// Registers the allocator hooks.
///
/// # Safety
/// Must not be called concurrently with itself or with a fork.
pub unsafe fn set_allocator_hooks(hooks: AllocatorHooks) {
    unsafe { ALLOCATOR_HOOKS.get().write(Some(hooks)) }
}

fn allocator_hooks() -> Option<AllocatorHooks> {
    unsafe { *ALLOCATOR_HOOKS.get() }
}

/// Takes the locks. The order matters: `setns` takes `FILETABLE` while holding
/// `DYNAMIC_PROC_INFO`, and growing the file table allocates while holding `FILETABLE`.
fn lock_all() {
    mem::forget(SIGACTIONS_LOCK.lock());
    mem::forget(DYNAMIC_PROC_INFO.lock());
    mem::forget(FILETABLE.lock());
    if let Some(hooks) = allocator_hooks() {
        unsafe { (hooks.lock)() }
    }
}

/// Releases the locks taken by [`ForkFds::copy`].
///
/// # Safety
/// Must only be called once per process that comes out of the address space copy, by the forking
/// thread.
pub(crate) unsafe fn unlock_all() {
    unsafe {
        if let Some(hooks) = allocator_hooks() {
            (hooks.unlock)();
        }
        FILETABLE.force_unlock();
        DYNAMIC_PROC_INFO.force_unlock();
        SIGACTIONS_LOCK.force_unlock();
    }
}

/// Reserves an entry in the upper file table, to be filled in by a later `SYS_DUP_INTO`.
fn reserve_fd() -> Result<usize> {
    let _siglock = tmp_disable_signals();
    Ok(FILETABLE.lock().insert_upper(0)? | syscall::UPPER_FDTBL_TAG)
}

fn release_fd(fd: usize) {
    let _siglock = tmp_disable_signals();
    let _ = FILETABLE.lock().remove(fd);
}

unsafe fn raw_dup_into(fd: usize, buf: &[u8], new_fd: usize) -> Result<usize> {
    unsafe {
        syscall::syscall4(
            syscall::SYS_DUP_INTO,
            fd,
            buf.as_ptr() as usize,
            buf.len(),
            new_fd,
        )
    }
}

/// File descriptors reserved for the copies made by [`ForkFds::copy`].
///
/// They have to be known, and allocated, before the locks are taken.
pub(crate) struct ForkFds {
    /// Copy of the file table of the current process.
    pub new_filetable: usize,
    /// Address space of the current process.
    pub cur_addrspace: usize,
    /// Copy of the address space of the current process.
    pub new_addrspace: usize,
}

impl ForkFds {
    pub fn reserve() -> Result<Self> {
        let new_filetable = reserve_fd()?;
        let cur_addrspace = reserve_fd().inspect_err(|_| release_fd(new_filetable))?;
        let new_addrspace = reserve_fd().inspect_err(|_| {
            release_fd(new_filetable);
            release_fd(cur_addrspace);
        })?;
        Ok(Self {
            new_filetable,
            cur_addrspace,
            new_addrspace,
        })
    }

    /// Copies the file table and the address space while no other thread holds any of the locks
    /// above. The child has to call [`unlock_all`] before it does anything else.
    ///
    /// `FILETABLE`, which is part of the address space, tracks what is in the kernel's file table.
    /// If another thread was able to close a file between the two copies, the child would consider
    /// a descriptor free that the kernel still has in use.
    pub fn copy(&self, thread_fd: usize, filetable_fd: usize) -> Result<()> {
        let _siglock = tmp_disable_signals();

        lock_all();
        let res = unsafe {
            // The file table goes first, so that the child does not inherit the other two.
            raw_dup_into(filetable_fd, b"copy", self.new_filetable)
                .and_then(|_| raw_dup_into(thread_fd, b"addrspace", self.cur_addrspace))
                .and_then(|_| raw_dup_into(self.cur_addrspace, b"exclusive", self.new_addrspace))
        };
        unsafe { unlock_all() };

        if let Err(error) = res {
            for fd in [self.new_filetable, self.cur_addrspace, self.new_addrspace] {
                // Also releases the entry if the kernel does not know the descriptor.
                let _ = crate::sys::close(fd);
            }
            return Err(error);
        }
        Ok(())
    }
}
