use std::sync::Arc;
use dioxus::prelude::*;

pub trait Platform: Send + Sync + 'static {
    fn input_mode(&self) -> InputMode;
    fn performance_tier(&self) -> PerformanceTier;
    fn supports_hover(&self) -> bool;
    fn touch_min_size(&self) -> f32 { 44.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Mouse,
    Touch,
    Hybrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceTier {
    Low,
    Medium,
    High,
}

#[derive(Clone)]
pub struct PlatformContext(pub Arc<dyn Platform>);

impl PlatformContext {
    pub fn get(&self) -> &dyn Platform {
        &*self.0
    }
}

pub type PlatformRef = Arc<dyn Platform>;

pub fn use_platform() -> PlatformContext {
    use_context::<PlatformContext>()
}
