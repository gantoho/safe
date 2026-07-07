use dioxus::prelude::*;
use crate::primitives::switch::SwitchHeadless;

/// 带 BEM 样式的开关组件。
///
/// 基于 `SwitchHeadless` 构建，通过 BEM 类名（`safe-switch__track--checked` 等）提供预设样式。
#[component]
pub fn Switch(
    #[props(default)]
    checked: bool,
    #[props(default)]
    disabled: bool,
    on_change: Option<EventHandler<bool>>,
) -> Element {
    let track_class = build_track_class(checked, disabled);

    rsx! {
        SwitchHeadless {
            checked,
            disabled,
            on_change,
            div {
                class: "{track_class}",
                div {
                    class: "safe-switch__thumb",
                    "data-checked": checked
                }
            }
        }
    }
}

fn build_track_class(checked: bool, disabled: bool) -> String {
    let mut classes = vec!["safe-switch__track".to_string()];

    if checked {
        classes.push("safe-switch__track--checked".to_string());
    }
    if disabled {
        classes.push("safe-switch__track--disabled".to_string());
    }

    classes.join(" ")
}
