use crate::ShaderPath;

#[derive(Debug, Clone)]
pub struct Shader {
    vertex: &'static str,
    fragment: &'static str,
}

impl Shader {
    pub fn new(vertex: &'static str, fragment: &'static str) -> Self {
        Self { vertex, fragment }
    }
}

impl Shader {
    pub fn vertex(&self) -> &'static str {
        self.vertex
    }

    pub fn fragment(&self) -> &'static str {
        self.fragment
    }
}

impl Shader {
    pub fn from_str(path: ShaderPath) -> Self {
        Self {
            vertex: path.vertex(),
            fragment: path.fragment(),
        }
    }
}
