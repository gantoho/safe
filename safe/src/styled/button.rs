use dioxus::prelude::*;
use crate::primitives::button::ButtonHeadless;
use crate::theme::provider::use_theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Filled,
    Outlined,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    #[default]
    Md,
    Sm,
    Lg,
}

/// 带 BEM 样式的按钮组件。
///
/// 基于 `ButtonHeadless` 构建，通过 BEM 类名（`safe-btn--filled` 等）提供预设样式。
/// 样式由 CSS 文件 `safe.css` 提供。
#[component]
pub fn Button(
    #[props(default)]
    variant: ButtonVariant,
    #[props(default)]
    size: ButtonSize,
    #[props(default)]
    disabled: bool,
    #[props(default)]
    loading: bool,
    on_click: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    let _theme = use_theme();
    let class = build_button_class(&variant, &size, disabled, loading);

    rsx! {
        ButtonHeadless {
            disabled,
            loading,
            on_click,
            div {
                class: "{class}",
                {children}
            }
        }
    }
}

/// 生成符合 BEM 规范的类名
/// Block:     `safe-btn`
/// Modifiers: `--filled`, `--outlined`, `--text`, `--sm`, `--md`, `--lg`, `--disabled`, `--loading`
fn build_button_class(
    variant: &ButtonVariant,
    size: &ButtonSize,
    disabled: bool,
    loading: bool,
) -> String {
    let mut classes = vec!["safe-btn".to_string()];

    let variant_mod = match variant {
        ButtonVariant::Filled => "safe-btn--filled",
        ButtonVariant::Outlined => "safe-btn--outlined",
        ButtonVariant::Text => "safe-btn--text",
    };
    classes.push(variant_mod.to_string());

    let size_mod = match size {
        ButtonSize::Sm => "safe-btn--sm",
        ButtonSize::Md => "safe-btn--md",
        ButtonSize::Lg => "safe-btn--lg",
    };
    classes.push(size_mod.to_string());

    if disabled {
        classes.push("safe-btn--disabled".to_string());
    }
    if loading {
        classes.push("safe-btn--loading".to_string());
    }

    classes.join(" ")
}
