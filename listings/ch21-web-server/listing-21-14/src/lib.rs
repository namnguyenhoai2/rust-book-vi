// ANCHOR: here
use std::thread;

pub struct ThreadPool {
    threads: Vec<thread::JoinHandle<()>>,
}

impl ThreadPool {
    // --snip--
    // ANCHOR_END: here
    /// Tạo một ThreadPool mới.
    ///
    /// Kích thước là số luồng trong pool.
    ///
    /// # Hoảng loạn
    ///
    /// Hàm `new` sẽ panic nếu kích thước bằng không.
    // ANCHOR: here
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let mut threads = Vec::with_capacity(size);

        for _ in 0..size {
            // tạo một số luồng và lưu chúng vào vector
        }

        ThreadPool { threads }
    }
    // --snip--
    // ANCHOR_END: here

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
    }
    // ANCHOR: here
}
// ANCHOR_END: here
