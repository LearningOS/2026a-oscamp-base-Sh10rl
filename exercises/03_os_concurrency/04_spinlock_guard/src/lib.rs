//! # RAII Spin Lock Guard
//!
//! In this exercise, you will implement an RAII guard for a spin lock, causing the lock to be automatically released when leaving scope.
//! This is a classic application of Rust's ownership system in systems programming.
//!
//! ## Key Points
//! - RAII (Resource Acquisition Is Initialization) pattern
//! - `Deref` / `DerefMut` traits for transparent access
//! - `Drop` trait for automatic release
//! - Why manual lock/unlock is unsafe (forgetting unlock, panic without release)

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SpinLock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for SpinLock<T> {}
unsafe impl<T: Send> Send for SpinLock<T> {}

/// Spin lock guard: RAII handle holding the lock.
/// Automatically releases the lock when SpinGuard is dropped.
pub struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> SpinLock<T> {
    pub fn new(data: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    /// Acquire lock, returning SpinGuard.
    ///
    /// TODO: Spin-wait to acquire lock (compare_exchange), return SpinGuard on success.
    pub fn lock(&self) -> SpinGuard<'_, T> {
        // TODO: Spin-wait to acquire lock
        while self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
        // TODO: Return SpinGuard { lock: self }
        // SpinGuard holds a reference to the SpinLock, ensuring the lock is held while the guard exists
        SpinGuard { lock: self }
    }
}

// TODO: Implement Deref trait for SpinGuard
// Return &T, obtained via self.lock.data.get()
impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // Spinguard -> SpinLock -> UnsafeCell -> T
        unsafe { &*self.lock.data.get() } // 指向T的裸指针
    }
}

// TODO: Implement DerefMut trait for SpinGuard
// Return &mut T
impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SpinGuard -> SpinLock -> UnsafeCell -> T
        // 要考虑写安全问题，线程内只能有拿到一个T的可变引用
        // 线程内部要拿到T的可变引用必须调用该函数，其接收SpinGuard的可变引用，由于rust读写互斥，所以线程内部不会把T写坏
        unsafe { &mut *self.lock.data.get() } // 指向T的裸指针，函数返回T的可变引用
    }
}

// TODO: Implement Drop trait for SpinGuard
// Set lock.locked to false (Release ordering)
impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        // Release：保证临界区内对 data 的写入都在 locked = false 之前完成，下一个 Acquire 拿锁的核能看到
        // panic 时栈展开也会调用 drop，所以锁一定会被释放
        self.lock.locked.store(false, Ordering::Release);

        /* 栈展开
        fn step2(lock2: &SpinLock<i32>) {
            let guard2 = lock2.lock(); // 拿到锁 2
            panic!("出错了");          // 这里崩溃，后面的代码全部跳过
        }

        fn step1(lock1: &SpinLock<i32>, lock2: &SpinLock<i32>) {
            let guard1 = lock1.lock(); // 拿到锁 1
            step2(lock2);
        }
        ---
        step2 发生 panic! 后，栈展开按下面三步执行：
        1. 停在 step2，自动调用 guard2.drop() 释放锁 2，退出 step2。
        2. 退回 step1，自动调用 guard1.drop() 释放锁 1，退出 step1。
        3. 继续往回退，直到当前线程彻底结束。
        因为每一层的 drop() 都被老老实实执行了一遍，锁也就跟着释放了，其他线程还能继续拿锁干活。
         */
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn test_guard_auto_release() {
        let lock = SpinLock::new(0u32);
        {
            let mut guard = lock.lock();
            *guard = 42;
            // guard drops here, automatically releasing lock
        }
        // Should be able to acquire lock again
        let guard = lock.lock();
        assert_eq!(*guard, 42);
    }

    #[test]
    fn test_guard_deref() {
        let lock = SpinLock::new(String::from("hello"));
        let guard = lock.lock();
        assert_eq!(guard.len(), 5);
        assert_eq!(&*guard, "hello");
    }

    #[test]
    fn test_guard_deref_mut() {
        let lock = SpinLock::new(Vec::<i32>::new());
        {
            let mut guard = lock.lock();
            guard.push(1);
            guard.push(2);
            guard.push(3);
        }
        let guard = lock.lock();
        assert_eq!(&*guard, &[1, 2, 3]);
    }

    #[test]
    fn test_concurrent_with_guard() {
        let lock = Arc::new(SpinLock::new(0u64));
        let mut handles = vec![];

        for _ in 0..10 {
            let l = Arc::clone(&lock);
            handles.push(thread::spawn(move || {
                for _ in 0..1000 {
                    let mut guard = l.lock();
                    *guard += 1;
                    // guard automatically released
                }
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        assert_eq!(*lock.lock(), 10000);
    }

    #[test]
    fn test_panic_safety() {
        let lock = Arc::new(SpinLock::new(0u32));
        let l = Arc::clone(&lock);

        let result = thread::spawn(move || {
            let mut guard = l.lock();
            *guard = 42;
            panic!("intentional panic");
        })
        .join();

        assert!(result.is_err());
        // Even if thread panics, guard's Drop should release lock
        // Note: this test may have different results due to panic unwind behavior
    }
}
