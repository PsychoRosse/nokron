use crate::Color;

#[derive(Debug, Clone)]
pub struct Material {
    color: Color,
}

impl Material {
    pub fn new(color: Color) -> Self {
        Self { color }
    }
}

impl Material {
    pub fn color(&self) -> Color {
        self.color
    }

    pub fn color_value(&self) -> [f32; 4] {
        self.color.value()
    }
}
