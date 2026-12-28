//! Makepad Kit. Register upstream widgets, then this crate, then your app.
//! All Button recipes keep the upstream ButtonRef and ButtonAction contract.
pub use makepad_widgets;

pub mod components;
pub mod theme;

pub mod prelude {
    pub use crate::components::button::{ButtonMetrics, ButtonSize, ButtonVariant};
    pub use crate::makepad_widgets::*;
}

pub fn script_mod(vm: &mut makepad_widgets::ScriptVm) {
    theme::install(vm);
    components::button::script_mod(vm);
}
