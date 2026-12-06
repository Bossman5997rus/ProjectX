pub mod scene;

use serde::{Deserialize, Serialize};

/// Идентификатор сущности. u64, потолка нет.
pub type EntityId = u64;

/// Сцена: набор сущностей с операциями CRUD + сериализация.
pub use scene::Scene;

/// Серилизатор — TODO:unimplemented
pub trait Serializer {
    fn serialize(&self) -> Result<Vec<u8>, serde_json::Error>;
    fn deserialize(data: &[u8]) -> Result<Self, serde_json::Error>
    where
        Self: Sized;
}

/// Аллокатор — TODO:unimplemented
pub trait IAllocator {
    fn alloc(size: usize) -> *mut u8;
    fn dealloc(ptr: *mut u8, size: usize);
}

/// Часы — TODO:unimplemented
pub struct Clock {
    pub elapsed: f64,
}

impl Clock {
    pub fn new() -> Self {
        Self { elapsed: 0.0 }
    }

    pub fn now(&self) -> f64 {
        self.elapsed
    }

    pub fn tick(&mut self, dt: f64) {
        self.elapsed += dt;
    }
}
