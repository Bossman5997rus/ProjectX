/// Многопоточный пул.
/// Цели: ubuntu/macos/windows.

use std::sync::{Arc, Mutex};
use std::thread;

/// Задача для выполнения в пуле.
type Task = Box<dyn FnOnce() + Send + 'static>;

/// Многопоточный пул.
pub struct ThreadPool {
    workers: Arc<Mutex<Vec<Option<thread::JoinHandle<()>>>>>,
}

impl ThreadPool {
    /// Создать пул с заданным количеством рабочих потоков.
    pub fn new(thread_count: usize) -> Self {
        let workers = Arc::new(Mutex::new(Vec::with_capacity(thread_count)));

        for _ in 0..thread_count {
            let workers = Arc::clone(&workers);
            let handle = thread::spawn(move || {
                // Простой рабочий цикл: ждёт задачи
                // В реальной реализации — канал для задач
            });
            workers.lock().unwrap().push(Some(handle));
        }

        Self { workers }
    }

    /// Выполнить задачу.
    pub fn spawn<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        // Простая реализация: запускаем новый поток
        // В реальной реализации — очередь задач
        thread::spawn(f);
    }

    /// Количество рабочих потоков.
    pub fn thread_count(&self) -> usize {
        self.workers.lock().unwrap().len()
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        let workers = self.workers.lock().unwrap();
        for worker in workers.iter().flatten() {
            worker.thread().unpark();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_pool() {
        let pool = ThreadPool::new(4);
        assert_eq!(pool.thread_count(), 4);
    }

    #[test]
    fn test_spawn_task() {
        let pool = ThreadPool::new(2);
        let counter = Arc::new(Mutex::new(0u32));

        for _ in 0..5 {
            let counter = Arc::clone(&counter);
            pool.spawn(move || {
                let mut c = counter.lock().unwrap();
                *c += 1;
            });
        }

        // Даем потокам время на выполнение
        thread::sleep(std::time::Duration::from_millis(100));

        let c = counter.lock().unwrap();
        assert_eq!(*c, 5);
    }
}
