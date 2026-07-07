use dioxus::prelude::*;

pub fn use_controlled<T: Clone + 'static>(
    external: Option<Signal<T>>,
    default: T,
) -> Signal<T> {
    if let Some(signal) = external {
        signal
    } else {
        use_signal(|| default)
    }
}
