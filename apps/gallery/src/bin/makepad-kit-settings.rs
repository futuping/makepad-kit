pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
use makepad_kit_web_shell::{catalog::PageId, register_all, PortalState};

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.web_root.*
    startup() do #(App::script_component(vm)){
        ui: PortalUi{}
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    state: PortalState,
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.state
            .ensure_init(cx, &self.ui, PageId::WorkspaceSettings);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.state.handle_actions(cx, &self.ui, actions);
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        register_all(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        let _sel_scope = SelectableHostScope::enter();
        self.state.prepare_event(cx, &self.ui, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.state.handle_event(cx, &self.ui, event);
        self.match_event(cx, event);
        if matches!(event, Event::LiveEdit) {
            self.state.sync_page(cx, &self.ui, false);
        }
    }
}
