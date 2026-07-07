use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignTokens {
    pub color_primary: String,
    pub color_surface: String,
    pub color_text: String,
    pub color_text_secondary: String,
    pub radius: f32,
    pub font_size_base: f32,
}

impl Default for DesignTokens {
    fn default() -> Self {
        Self {
            color_primary: "#3b82f6".into(),
            color_surface: "#ffffff".into(),
            color_text: "#1f2937".into(),
            color_text_secondary: "#6b7280".into(),
            radius: 6.0,
            font_size_base: 14.0,
        }
    }
}
