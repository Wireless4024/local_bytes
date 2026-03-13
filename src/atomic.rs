use std::{cell::Cell, sync::atomic::Ordering};

#[derive(Clone)]
#[repr(transparent)]
pub struct AtomicU32(Cell<u32>, core::marker::PhantomData<*mut ()>);

#[allow(clippy::inline_always)]
impl AtomicU32 {
    #[inline(always)]
    pub const fn new(val: u32) -> Self {
        Self(Cell::new(val), core::marker::PhantomData)
    }

    #[inline(always)]
    pub fn fetch_add(&self, p0: u32, p1: Ordering) -> u32 {
        let prev = self.load(p1);
        self.0.set(prev.wrapping_add(p0));
        prev
    }

    #[inline(always)]
    pub const fn load(&self, _p0: Ordering) -> u32 {
        self.0.get()
    }

    #[inline(always)]
    pub fn fetch_sub(&self, p0: u32, p1: Ordering) -> u32 {
        let prev = self.load(p1);
        self.0.set(prev.wrapping_sub(p0));
        prev
    }
}

impl core::fmt::Debug for AtomicU32 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.get().fmt(f)
    }
}

impl core::fmt::Display for AtomicU32 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.get().fmt(f)
    }
}
