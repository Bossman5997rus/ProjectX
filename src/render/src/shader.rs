/// Handle шейдера — идентификатор, не указатель.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);

impl ShaderHandle {
    pub fn invalid() -> Self {
        Self(0)
    }
}
