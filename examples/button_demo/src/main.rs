use std::sync::Arc;
use dioxus::prelude::*;
use dioxus::document::Link;
use safe::prelude::*;
use safe::core::context::PlatformProp;
use safe::styled::button::{Button, ButtonVariant, ButtonSize};
use safe::styled::switch::Switch;
use safe::theme::Theme;
use safe::core::platform::{Platform, InputMode, PerformanceTier};

fn main() {
    dioxus::launch(app);
}

#[derive(Clone)]
struct DummyPlatform;
impl Platform for DummyPlatform {
    fn input_mode(&self) -> InputMode { InputMode::Mouse }
    fn performance_tier(&self) -> PerformanceTier { PerformanceTier::High }
    fn supports_hover(&self) -> bool { true }
}

fn app() -> Element {
    let platform: Arc<dyn Platform> = Arc::new(DummyPlatform);
    let mut switch_on = use_signal(|| false);

    rsx! {
        Link { rel: "stylesheet", href: "assets/safe.css" }
        SafeProvider {
            platform: PlatformProp(platform),
            theme: Theme::default(),
            children: rsx! {
                div {
                    style: "padding: 30px; display: flex; flex-direction: column; gap: 24px; font-family: system-ui, sans-serif;",

                    // ---- Button Section ----
                    div {
                        h2 { "Button 组件" }
                        div {
                            style: "display: flex; gap: 12px; flex-wrap: wrap; align-items: center;",
                            Button {
                                variant: ButtonVariant::Filled,
                                on_click: move |_| println!("Filled clicked"),
                                "Filled"
                            }
                            Button {
                                variant: ButtonVariant::Outlined,
                                on_click: move |_| println!("Outlined clicked"),
                                "Outlined"
                            }
                            Button {
                                variant: ButtonVariant::Text,
                                on_click: move |_| println!("Text clicked"),
                                "Text"
                            }
                            Button {
                                variant: ButtonVariant::Filled,
                                disabled: true,
                                "Disabled"
                            }
                            Button {
                                variant: ButtonVariant::Filled,
                                loading: true,
                                "Loading"
                            }
                            Button {
                                variant: ButtonVariant::Filled,
                                size: ButtonSize::Sm,
                                "Small"
                            }
                            Button {
                                variant: ButtonVariant::Filled,
                                size: ButtonSize::Lg,
                                "Large"
                            }
                        }
                    }

                    // ---- Switch Section ----
                    div {
                        h2 { "Switch 组件" }
                        div {
                            style: "display: flex; gap: 16px; align-items: center;",
                            Switch {
                                checked: *switch_on.read(),
                                on_change: move |val| switch_on.set(val),
                            }
                            span { "当前状态: {switch_on}" }
                        }
                        div {
                            style: "display: flex; gap: 16px; align-items: center; margin-top: 8px;",
                            Switch {
                                checked: true,
                                disabled: true,
                            }
                            span { style: "color: #999;", "禁用（已开启）" }
                        }
                    }
                }
            }
        }
    }
}
