use serde::{Serialize, Deserialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RenderSize { Px512, Px700, Px1400, Px2100, Px2800, Px5600, Custom(u32) }

impl RenderSize {
    pub fn pixels(&self) -> u32 {
        match self {
            RenderSize::Px512 => 512,
            RenderSize::Px700 => 700,
            RenderSize::Px1400 => 1400,
            RenderSize::Px2100 => 2100,
            RenderSize::Px2800 => 2800,
            RenderSize::Px5600 => 5600,
            RenderSize::Custom(v) => *v,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            RenderSize::Px512 => "512",
            RenderSize::Px700 => "700",
            RenderSize::Px1400 => "1400",
            RenderSize::Px2100 => "2100",
            RenderSize::Px2800 => "2800",
            RenderSize::Px5600 => "5600",
            RenderSize::Custom(_) => "custom",
        }
    }
}
