pub mod provider;

use serde::{Deserialize, Serialize};
use crate::core::tokens::DesignTokens;
use crate::core::types::ColorScheme;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub tokens: DesignTokens,
    pub color_scheme: ColorScheme,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            tokens: DesignTokens::default(),
            color_scheme: ColorScheme::Light,
        }
    }
}
