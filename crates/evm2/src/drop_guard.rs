//! [mantle] Stand-in for `core::mem::DropGuard`, which is unstable on rustc 1.96, the version
//! SP1's guest toolchain (`succinct-1.96.0`) is built on. evm2 declares rust-version 1.100, where
//! the std type is usable; this copy only exists so the crate builds inside an SP1 zkVM guest.
//! Same behaviour as the std type: hold `inner`, expose it through `Deref`/`DerefMut`, and run
//! `f(inner)` exactly once when the guard is dropped (including during unwinding).
//! Remove this file and point the six call sites back at `core::mem::DropGuard` once SP1 ships a
//! toolchain on which it is stable.

use core::{
    mem::ManuallyDrop,
    ops::{Deref, DerefMut},
};

pub(crate) struct DropGuard<T, F: FnOnce(T)> {
    inner: ManuallyDrop<T>,
    f: ManuallyDrop<F>,
}

impl<T, F: FnOnce(T)> DropGuard<T, F> {
    #[inline]
    pub(crate) const fn new(inner: T, f: F) -> Self {
        Self { inner: ManuallyDrop::new(inner), f: ManuallyDrop::new(f) }
    }
}

impl<T, F: FnOnce(T)> Deref for DropGuard<T, F> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        &self.inner
    }
}

impl<T, F: FnOnce(T)> DerefMut for DropGuard<T, F> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}

impl<T, F: FnOnce(T)> Drop for DropGuard<T, F> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: both fields are taken exactly once, here, and never touched again.
        let (inner, f) =
            unsafe { (ManuallyDrop::take(&mut self.inner), ManuallyDrop::take(&mut self.f)) };
        f(inner);
    }
}
