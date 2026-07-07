use dioxus::prelude::*;

/// SwitchState：开关基元组件的交互状态
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwitchState {
    pub checked: bool,
    pub disabled: bool,
    pub focused: bool,
}

/// SwitchActions：开关行为层暴露的操作契约
pub trait SwitchActions {
    fn toggle(&self);
    fn focus(&self);
}

/// 无样式的开关组件（Headless）
///
/// 只管理选中状态、交互逻辑和可访问性属性，不包含任何视觉样式。
/// 状态通过 `data-*` 和 `aria-*` 属性暴露到 DOM。
#[component]
pub fn SwitchHeadless(
    #[props(default)]
    checked: bool,
    #[props(default)]
    disabled: bool,
    on_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let mut focused = use_signal(|| false);

    rsx! {
        div {
            role: "switch",
            tabindex: if disabled { None } else { Some(0) },
            "aria-checked": checked,
            "data-checked": checked,
            "data-disabled": disabled,
            "data-focused": *focused.read(),
            class: "safe-switch-base",
            onfocus: move |_| focused.set(true),
            onblur: move |_| focused.set(false),
            onclick: move |_| {
                if !disabled {
                    if let Some(handler) = &on_change {
                        handler.call(!checked);
                    }
                }
            },
            onkeydown: move |e| {
                let key = e.key();
                if (key == Key::Enter || key == Key::Character(" ".to_string())) && !disabled {
                    e.prevent_default();
                    if let Some(handler) = &on_change {
                        handler.call(!checked);
                    }
                }
            },
            {children}
        }
    }
}
