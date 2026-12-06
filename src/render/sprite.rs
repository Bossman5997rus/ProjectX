/// Пакет спрайтов для batch-рендеринга.
#[derive(Debug, Clone)]
pub struct SpriteBatch {
    /// Спрайты: (x, y, z, width, height)
    pub sprites: Vec<([f32; 3], f32, f32)>,
}

impl SpriteBatch {
    /// Создать пустой пакет.
    pub fn new() -> Self {
        Self {
            sprites: Vec::new(),
        }
    }

    /// Добавить спрайт.
    pub fn add(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32) {
        self.sprites.push(([x, y, z], w, h));
    }

    /// Количество спрайтов.
    pub fn len(&self) -> usize {
        self.sprites.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sprites.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let batch = SpriteBatch::new();
        assert_eq!(batch.len(), 0);
    }

    #[test]
    fn test_add() {
        let mut batch = SpriteBatch::new();
        batch.add(0.0, 0.0, 0.0, 1.0, 1.0);
        batch.add(1.0, 1.0, 0.0, 2.0, 2.0);
        assert_eq!(batch.len(), 2);
    }
}
