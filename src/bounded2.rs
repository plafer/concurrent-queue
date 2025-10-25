use alloc::boxed::Box;
use core::mem::MaybeUninit;
use std::sync::Mutex;

use crate::{PopError, PushError};

struct Inner<T> {
    head: usize,
    tail: usize,
    buffer: Box<[MaybeUninit<T>]>,
    is_closed: bool,
}

pub struct Bounded2<T> {
    inner: Mutex<Inner<T>>,
    cap: usize,
}

impl<T> Bounded2<T> {
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0, "capacity must be positive");

        let inner = Inner {
            head: 0,
            tail: 0,
            buffer: Box::new_uninit_slice(cap),
            is_closed: false,
        };
        Self {
            inner: Mutex::new(inner),
            cap,
        }
    }

    pub fn push(&self, value: T) -> Result<(), PushError<T>> {
        let mut inner = self.inner.lock().unwrap();
        if inner.is_closed {
            return Err(PushError::Closed(value));
        }

        let head = inner.head;
        let tail = inner.tail;
        let cap = self.cap;

        if (tail + 1) % cap == head {
            return Err(PushError::Full(value));
        }

        // Do the update
        inner.buffer[tail] = MaybeUninit::new(value);
        inner.tail = (tail + 1) % cap;

        Ok(())
    }

    pub fn pop(&self) -> Result<T, PopError> {
        let mut inner = self.inner.lock().unwrap();

        let head = inner.head;
        let tail = inner.tail;
        let cap = self.cap;

        if inner.is_closed {
            return Err(PopError::Closed);
        }

        if head == tail {
            return Err(PopError::Empty);
        }

        // Do the update
        let value = {
            // We're allowed to create a `&mut` here, because `inner: MutexGuard` is an owned value!
            // Basically we acquired the mutex, so this thread is guaranteed to be the only one with a `&mut` to it.
            // That's the whole point.
            // Bounded<T> needs to use a `UnsafeCell`, because you are never guaranteed to be the only thread
            let value = std::mem::replace(&mut inner.buffer[head], MaybeUninit::uninit());
            unsafe { value.assume_init() }
        };

        inner.head = (head + 1) % cap;

        Ok(value)
    }

    pub fn close(&self) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let was_closed = inner.is_closed;

        // Do the update
        inner.is_closed = true;

        !was_closed
    }

    pub fn is_closed(&self) -> bool {
        let inner = self.inner.lock().unwrap();

        inner.is_closed
    }

    pub fn capacity(&self) -> Option<usize> {
        Some(self.cap)
    }

    pub fn is_empty(&self) -> bool {
        let inner = self.inner.lock().unwrap();

        inner.head == inner.tail
    }

    pub fn is_full(&self) -> bool {
        let inner = self.inner.lock().unwrap();

        (inner.tail + 1) % self.cap == inner.head
    }

    pub fn len(&self) -> usize {
        let inner = self.inner.lock().unwrap();

        todo!()
    }
}
