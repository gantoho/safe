use dioxus::prelude::*;

pub fn use_toggle(init: bool) -> (Signal<bool>, impl FnMut()) {
    let mut state = use_signal(|| init);
    let toggle = move || state.toggle();
    (state, toggle)
}
