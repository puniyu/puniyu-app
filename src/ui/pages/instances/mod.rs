mod card;
mod editor;
mod welcome;

use crate::{
    instance::{InstanceId, InstanceManager},
    settings::Settings,
    ui::{
        components::heading,
        layout::{self, permanent},
        theme::{brand, paint, tint},
    },
};
use card::instance_card;
use editor::Editor;
use nsh_core::prelude::*;
use puniyu_design::{
    Size, button, icon,
    styles::{color, font, radius, spacing},
};
use welcome::welcome;

const FOLDER: &str = "M3 5H10L12 7H21V20H3ZM3 10H21";
const WEB: &str =
    "M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M3 12H21M12 3C6 8 6 16 12 21C18 16 18 8 12 3Z";

fn hint(key: &'static str) -> Text {
    text(move || t!(key))
        .text_size(px(font::BODY.size))
        .line_height(px(21.))
        .text_color(paint(color::FOREGROUND_SECONDARY))
}

fn add_button(settings: Settings, editor: Editor) -> impl IntoElement {
    dynamic(move || {
        button(t!("addInstance"))
            .brand(brand(settings))
            .size(Size::Lg)
            .on_press(move || editor.add(is_desktop()))
    })
}

fn emblem(settings: Settings, local: bool) -> View {
    view()
        .size(px(40.))
        .flex_shrink_0()
        .rounded(px(radius::LG))
        .items_center()
        .justify_center()
        .bg(move || tint(settings))
        .child(icon("custom").path(if local { FOLDER } else { WEB }))
}

fn launch_url(manager: InstanceManager, url: String) {
    let answer = open_url(url);
    spawn(async move {
        if !answer.await {
            manager.notify(t!("openFailed"));
        }
    });
}

pub(super) fn page(
    settings: Settings,
    manager: InstanceManager,
    open_logs: impl Fn(InstanceId) + Copy + 'static,
) -> impl IntoElement {
    let editor = Editor::new();
    let content = dynamic(move || {
        let items = manager.list();
        if items.is_empty() {
            return welcome(settings, editor);
        }
        let total = items.len();
        let summary = view()
            .flex_1()
            .min_w(px(0.))
            .child(when(permanent, || {
                heading(text(|| t!("dashboard")), font::PAGE, 1)
            }))
            .child(
                text(move || {
                    t!(
                        "instanceCount",
                        total = total,
                        running = manager.running_count()
                    )
                })
                .text_size(px(font::BODY.size))
                .text_color(paint(color::FOREGROUND_SECONDARY)),
            );
        let mut list = view().gap(px(spacing::LG)).child(
            view()
                .flex_row()
                .items_center()
                .gap(px(spacing::SM))
                .child(summary)
                .child(add_button(settings, editor)),
        );
        for item in items {
            list = list.child(instance_card(settings, manager, editor, item, open_logs));
        }
        list
    });
    layout::page(
        "dashboard",
        view()
            .w_full()
            .child(content)
            .child(editor.dialogs(settings, manager)),
    )
}
