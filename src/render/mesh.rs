/// Геометрический меш.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Mesh {
    /// Вершины: (x, y, z)
    pub vertices: Vec<[f32; 3]>,
    /// Индексы
    pub indices: Vec<u32>,
}

impl Mesh {
    /// Создать пустой меш.
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// Добавить вершину.
    pub fn add_vertex(&mut self, v: [f32; 3]) {
        self.vertices.push(v);
    }

    /// Добавить индекс.
    pub fn add_index(&mut self, i: u32) {
        self.indices.push(i);
    }

    /// Создать квадрат (2 вершины, 6 индексов — 2 треугольника).
    pub fn quad() -> Self {
        let mut mesh = Self::new();
        // 4 угла квадрата
        mesh.add_vertex([-0.5, -0.5, 0.0]);
        mesh.add_vertex([0.5, -0.5, 0.0]);
        mesh.add_vertex([0.5, 0.5, 0.0]);
        mesh.add_vertex([-0.5, 0.5, 0.0]);
        // 2 треугольника
        mesh.add_index(0);
        mesh.add_index(1);
        mesh.add_index(2);
        mesh.add_index(0);
        mesh.add_index(2);
        mesh.add_index(3);
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let mesh = Mesh::new();
        assert_eq!(mesh.vertices.len(), 0);
        assert_eq!(mesh.indices.len(), 0);
    }

    #[test]
    fn test_quad() {
        let mesh = Mesh::quad();
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.indices.len(), 6);
    }
}
