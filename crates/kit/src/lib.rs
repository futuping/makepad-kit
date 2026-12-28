//! Makepad Kit. Register upstream widgets, then this crate, then your app.
//! All Button recipes keep the upstream ButtonRef and ButtonAction contract.
pub use makepad_widgets;
use makepad_widgets::ScriptVmCx;

pub mod components;
mod navigation;
pub mod theme;

pub mod prelude {
    pub use crate::components::button::{ButtonMetrics, ButtonSize, ButtonVariant};
    pub use crate::makepad_widgets::*;
}

pub fn script_mod(vm: &mut makepad_widgets::ScriptVm) {
    theme::install(vm);
    navigation::install(vm.cx_mut());
    components::button::script_mod(vm);
}
