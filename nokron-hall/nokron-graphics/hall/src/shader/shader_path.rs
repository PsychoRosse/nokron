pub struct ShaderPath {
    vertex: &'static str,
    fragment: &'static str,
}

impl ShaderPath {
    pub const fn new(vertex: &'static str, fragment: &'static str) -> Self {
        Self { vertex, fragment }
    }

    pub const fn vertex(&self) -> &'static str {
        self.vertex
    }

    pub const fn fragment(&self) -> &'static str {
        self.fragment
    }
}
