mod app;
mod instance;
mod settings;
mod ui;

use nsh_core::prelude::*;

#[native_module("puniyu/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
    registry.assets(assets!());
}

#[component]
pub fn App() -> impl IntoElement {
    app::root()
}
