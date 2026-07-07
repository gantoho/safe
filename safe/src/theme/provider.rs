use dioxus::prelude::*;
use super::Theme;

#[component]
pub fn ThemeProvider(theme: Theme, children: Element) -> Element {
    use_context_provider(|| theme);
    rsx! {
        {children}
    }
}

pub fn use_theme() -> Theme {
    use_context::<Theme>()
}

pub fn use_color_scheme() -> crate::core::types::ColorScheme {
    use_theme().color_scheme
}
