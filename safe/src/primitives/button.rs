use dioxus::prelude::*;

/// ButtonState：基元组件暴露的交互状态
///
/// 用户可以通过 data 属性（如 `data-pressed`、`data-hovered`）在 CSS 中
/// 使用属性选择器来控制样式，也可以通过 ButtonState 结构体在 Render Prop 模式中访问。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonState {
    pub pressed: bool,
    pub hovered: bool,
    pub focused: bool,
    pub disabled: bool,
    pub loading: bool,
}

/// ButtonActions：行为层暴露的操作契约
///
/// 定义基元组件支持的交互操作。样式变体和用户代码可以依赖此接口。
pub trait ButtonActions {
    /// 触发点击
    fn click(&self);
    /// 获取焦点
    fn focus(&self);
}

/// 无样式的按钮组件（Headless）
///
/// 只管理交互状态、可访问性属性和键盘事件，不包含任何视觉样式。
/// 状态通过 `data-*` 属性暴露到 DOM，CSS 可使用属性选择器做样式绑定。
///
/// # 示例
/// ```rust
/// ButtonHeadless {
///     disabled: false,
///     on_click: move |_| {},
///     "点我"
/// }
/// ```
#[component]
pub fn ButtonHeadless(
    #[props(default)]
    disabled: bool,
    #[props(default)]
    loading: bool,
    on_click: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    let mut pressed = use_signal(|| false);
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);

    let state = ButtonState {
        pressed: *pressed.read(),
        hovered: *hovered.read(),
        focused: *focused.read(),
        disabled,
        loading,
    };

    rsx! {
        div {
            role: "button",
            tabindex: if disabled { None } else { Some(0) },
            class: "safe-btn-base",
            "data-pressed": state.pressed,
            "data-hovered": state.hovered,
            "data-focused": state.focused,
            "data-disabled": state.disabled,
            "data-loading": state.loading,
            "aria-disabled": state.disabled,
            onmousedown: move |_| pressed.set(true),
            onmouseup: move |_| pressed.set(false),
            onmouseleave: move |_| { pressed.set(false); hovered.set(false); },
            onmouseenter: move |_| hovered.set(true),
            onfocus: move |_| focused.set(true),
            onblur: move |_| focused.set(false),
            onclick: move |_| {
                if !disabled && !loading {
                    if let Some(handler) = &on_click {
                        handler.call(());
                    }
                }
            },
            onkeydown: move |e| {
                let key = e.key();
                if (key == Key::Enter || key == Key::Character(" ".to_string())) && !disabled && !loading {
                    e.prevent_default();
                    if let Some(handler) = &on_click {
                        handler.call(());
                    }
                }
            },
            {children}
        }
    }
}

impl ButtonActions for ButtonState {
    fn click(&self) {}
    fn focus(&self) {}
}
