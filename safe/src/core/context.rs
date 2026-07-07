use std::sync::Arc;
use dioxus::prelude::*;
use crate::theme::provider::ThemeProvider;
use crate::core::platform::{PlatformContext, PlatformRef};
use crate::theme::Theme;

/// 支持 PartialEq 的 PlatformRef 包装，用于组件属性比较。
#[derive(Clone)]
pub struct PlatformProp(pub PlatformRef);

impl PartialEq for PlatformProp {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Safe 组件库的根 Provider，提供 Platform 和 Theme 上下文。
#[component]
pub fn SafeProvider(
    platform: PlatformProp,
    theme: Option<Theme>,
    children: Element,
) -> Element {
    use_context_provider(|| PlatformContext(platform.0));
    let theme = theme.unwrap_or_default();
    rsx! {
        ThemeProvider {
            theme,
            children
        }
    }
}
