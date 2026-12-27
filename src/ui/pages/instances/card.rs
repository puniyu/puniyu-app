use super::{FOLDER, WEB, editor::Editor, emblem, hint, launch_url};
use crate::{
    instance::{Instance, InstanceId, InstanceManager, InstanceState},
    settings::Settings,
    ui::{
        components::{heading, status_text},
        layout::content_width,
        theme::{brand, paint},
    },
};
use nsh_core::prelude::*;
use puniyu_design::{
    ButtonVariant, button, card, icon,
    styles::{color, font, radius, size, spacing},
};
use std::path::Path;

fn tool(key: &'static str, path: &'static str, press: impl Fn() + 'static) -> View {
    view()
        .size(|| {
            px(if is_desktop() && window().width.0 >= size::TABLET {
                38.
            } else {
                size::TOUCH
            })
        })
        .rounded(px(radius::MD))
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Button)
        .label(move || t!(key))
        .focusable(true)
        .cursor(Cursor::Pointer)
        .focus_visible(|s| s.outline(px(2.)).outline_color(paint(color::FOCUS)))
        .hover(|s| s.bg(paint(color::SURFACE_HOVER)))
        .active(|s| s.bg(paint(color::SURFACE_ACTIVE)))
        .tooltip(
            view()
                .bg(paint(color::SURFACE_RAISED))
                .rounded(px(radius::MD))
                .p(px(spacing::SM))
                .child(text(move || t!(key)).text_color(paint(color::FOREGROUND))),
        )
        .on_press(press)
        .child(icon("custom").path(path))
}

fn status(state: InstanceState) -> View {
    let label = status_text(&state);
    let (bg, fg) = match state {
        InstanceState::Running(_) => (color::SUCCESS_BACKGROUND, color::SUCCESS_FOREGROUND),
        InstanceState::Failed(_) => (color::DANGER_BACKGROUND, color::DANGER_FOREGROUND),
        InstanceState::Stopping => (color::WARNING_BACKGROUND, color::WARNING_FOREGROUND),
        InstanceState::Stopped => (color::SURFACE_MUTED, color::FOREGROUND_SECONDARY),
    };
    view()
        .rounded(px(radius::MD))
        .bg(paint(bg))
        .px(px(spacing::SM))
        .py(px(spacing::XS))
        .child(
            text(label)
                .text_size(px(font::COMPACT.size))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(paint(fg)),
        )
}

fn header(settings: Settings, item: &Instance, state: Memo<InstanceState>) -> View {
    let local = item.is_local();
    let mut header = view()
        .flex_row()
        .items_center()
        .gap(px(spacing::SM))
        .child(emblem(settings, local))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .child(heading(
                    text(item.name.clone()).truncate(),
                    font::COMPONENT,
                    2,
                ))
                .child(hint(if local { "localInstance" } else { "webConsole" })),
        );
    if local {
        let narrow = computed(move || content_width(settings) < 420.);
        header = view()
            .gap(px(spacing::SM))
            .child(header.child(when(
                move || !narrow.get(),
                move || dynamic(move || status(state.get())),
            )))
            .child(when(
                move || narrow.get(),
                move || {
                    view()
                        .items_start()
                        .child(dynamic(move || status(state.get())))
                },
            ));
    }
    header
}

fn open_directory(manager: InstanceManager, directory: &Path) {
    if !directory.is_dir() {
        manager.notify(t!("invalidDirectory"));
        return;
    }
    let result = open_path(directory);
    spawn(async move {
        if result.await.is_err() {
            manager.notify(t!("openFailed"));
        }
    });
}

fn actions(
    settings: Settings,
    manager: InstanceManager,
    editor: Editor,
    item: Instance,
    state: Memo<InstanceState>,
    open_logs: impl Fn(InstanceId) + Copy + 'static,
) -> View {
    let id = item.id;
    let local = item.is_local();
    let mut actions = view()
        .flex_row()
        .items_center()
        .flex_wrap()
        .gap(px(spacing::XS));
    if is_desktop()
        && let Some(directory) = item.directory()
    {
        let run = move |result: Result<(), String>| {
            if let Err(message) = result {
                manager.notify(message)
            }
        };
        let directory = directory.to_owned();
        let name = item.name.clone();
        actions = actions
            .child(dynamic(move || match state.get() {
                InstanceState::Running(_) => button(t!("stop"))
                    .variant(ButtonVariant::Secondary)
                    .on_press(move || run(manager.stop(id))),
                InstanceState::Stopping => button(t!("stopping")).disabled(true),
                _ => button(t!("start"))
                    .brand(brand(settings))
                    .on_press(move || run(manager.start(id))),
            }))
            .child(when(
                move || matches!(state.get(), InstanceState::Running(_)),
                move || {
                    tool("restart", "M20 5V11H14M20 11A8 8 0 1 0 19 16", move || {
                        run(manager.restart(id))
                    })
                },
            ))
            .child(dynamic(move || {
                button(t!("logs"))
                    .aria_label(format!("{} · {}", t!("logs"), name))
                    .variant(ButtonVariant::Secondary)
                    .on_press(move || open_logs(id))
            }))
            .child(tool("openDirectory", FOLDER, move || {
                open_directory(manager, &directory)
            }));
    }
    if let Some(url) = item.console_url() {
        let url = url.to_owned();
        if local {
            actions = actions.child(tool("openConsole", WEB, move || {
                launch_url(manager, url.clone())
            }));
        } else {
            actions = actions.child(dynamic(move || {
                let url = url.clone();
                button(t!("openConsole"))
                    .brand(brand(settings))
                    .on_press(move || launch_url(manager, url.clone()))
            }));
        }
    }
    actions.child(view().flex_1()).child(when(
        move || !state.get().active(),
        move || {
            let edit = item.clone();
            let remove = item.clone();
            view()
                .flex_row()
                .gap(px(spacing::XS))
                .child(tool(
                    "editInstance",
                    "M4 16L16 4L20 8L8 20H4ZM13 7L17 11",
                    move || editor.edit(edit.clone()),
                ))
                .child(tool(
                    "removeInstance",
                    "M3 6H21M9 6V3H15V6M6 6L7 21H17L18 6M10 10V17M14 10V17",
                    move || editor.remove(remove.clone()),
                ))
        },
    ))
}

pub(super) fn instance_card(
    settings: Settings,
    manager: InstanceManager,
    editor: Editor,
    item: Instance,
    open_logs: impl Fn(InstanceId) + Copy + 'static,
) -> impl IntoElement {
    let id = item.id;
    let state = computed(move || manager.state(id));
    let header = header(settings, &item, state);
    let location = item
        .directory()
        .map(|dir| dir.display().to_string())
        .or_else(|| item.console_url().map(str::to_owned));
    let actions = actions(settings, manager, editor, item, state, open_logs);
    card(
        view()
            .gap(px(spacing::MD))
            .child(header)
            .child(location.map(|location| {
                text(location)
                    .truncate()
                    .font_family(format!("{}, {}", font::MONO, font::CJK))
                    .text_size(px(font::CODE.size))
                    .text_color(paint(color::FOREGROUND_SECONDARY))
            }))
            .child(dynamic(move || {
                if let InstanceState::Failed(error) = state.get() {
                    Some(
                        text(error)
                            .text_color(paint(color::DANGER_FOREGROUND))
                            .selectable(true),
                    )
                } else {
                    None
                }
            }))
            .child(actions),
    )
}
