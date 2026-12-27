use crate::{
    instance::{Instance, InstanceId, InstanceManager, InstanceState},
    settings::Settings,
    ui::{
        components::{heading, status_text},
        layout::{MAX_CONTENT_WIDTH, gutter},
        theme::{brand, paint},
    },
};
use nsh_core::prelude::*;
use puniyu_design::{
    ButtonVariant, LabelVariant, badge, button, input,
    styles::{color, font, radius, spacing},
};

pub(super) fn page(
    settings: Settings,
    manager: InstanceManager,
    log_id: Signal<Option<InstanceId>>,
    show_instances: impl Fn() + Copy + 'static,
) -> impl IntoElement {
    view()
        .size_full()
        .items_center()
        .px(|| px(gutter()))
        .pt(|| {
            px(if window().height.0 < 680. {
                spacing::XS
            } else {
                spacing::MD
            })
        })
        .pb(px(spacing::MD))
        .child(
            view()
                .size_full()
                .max_w(px(MAX_CONTENT_WIDTH))
                .child(dynamic(move || {
                    let profiles = manager.local_instances();
                    let Some(profile) = profiles
                        .iter()
                        .find(|p| Some(p.id) == log_id.get())
                        .or_else(|| profiles.first())
                    else {
                        return empty(settings, show_instances).into_element();
                    };
                    let id = profile.id;
                    let mut body = view().size_full().gap(px(spacing::MD)).child(
                        view().flex_row().child(
                            button(t!("back"))
                                .brand(brand(settings))
                                .variant(ButtonVariant::Ghost)
                                .on_press(show_instances),
                        ),
                    );
                    if profiles.len() > 1 {
                        body = body.child(selection(settings, &profiles, id, log_id));
                    }
                    body.child(console(settings, manager, id, profile.name.clone()))
                        .into_element()
                })),
        )
}

fn empty(settings: Settings, show_instances: impl Fn() + Copy + 'static) -> View {
    view()
        .size_full()
        .p(px(spacing::LG))
        .items_center()
        .justify_center()
        .gap(px(spacing::MD))
        .child(heading(text(|| t!("emptyLogs")), font::PAGE, 1))
        .child(text(|| t!("emptyLogsHint")).text_color(paint(color::FOREGROUND_SECONDARY)))
        .child(
            button(t!("goInstances"))
                .brand(brand(settings))
                .on_press(show_instances),
        )
}

fn selection(
    settings: Settings,
    profiles: &[Instance],
    id: InstanceId,
    log_id: Signal<Option<InstanceId>>,
) -> impl IntoElement {
    let mut choices = view().flex_row().flex_wrap().gap(px(spacing::XS));
    for p in profiles {
        let key = p.id;
        choices = choices.child(
            button(p.name.clone())
                .brand(brand(settings))
                .variant(if key == id {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .on_press(move || log_id.set(Some(key))),
        );
    }
    scroll().max_h(px(96.)).child(choices)
}

fn console(
    settings: Settings,
    manager: InstanceManager,
    id: InstanceId,
    name: String,
) -> impl IntoElement {
    let frozen = signal(None::<String>);
    let output = computed(move || frozen.get().unwrap_or_else(|| manager.logs(id).join("\n")));
    let follow = signal(true);
    view()
        .flex_1()
        .min_h(px(0.))
        .gap(px(spacing::SM))
        .child(header(manager, id, name))
        .child(toolbar(manager, id, frozen, output, follow))
        .child(log_output(output, follow))
        .child(command_input(settings, manager, id))
}

fn header(manager: InstanceManager, id: InstanceId, name: String) -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(spacing::SM))
        .child(heading(
            text(name).flex_1().min_w(px(0.)).number_of_lines(1),
            font::PAGE,
            1,
        ))
        .child(dynamic(move || {
            let state = manager.state(id);
            let variant = match state {
                InstanceState::Running(_) => LabelVariant::Success,
                InstanceState::Stopped => LabelVariant::Neutral,
                InstanceState::Stopping => LabelVariant::Warning,
                InstanceState::Failed(_) => LabelVariant::Danger,
            };
            badge(status_text(&state)).variant(variant)
        }))
}

fn toolbar(
    manager: InstanceManager,
    id: InstanceId,
    frozen: Signal<Option<String>>,
    output: Memo<String>,
    follow: Signal<bool>,
) -> View {
    let copied = signal(false);
    effect(move || {
        if copied.get() {
            set_timeout(std::time::Duration::from_millis(1500), move || {
                copied.set(false)
            });
        }
    });
    view()
        .flex_row()
        .flex_wrap()
        .gap(px(spacing::XS))
        .child(dynamic(move || {
            button(if frozen.with(|v| v.is_some()) {
                t!("resumeLogs")
            } else {
                t!("pauseLogs")
            })
            .variant(ButtonVariant::Secondary)
            .on_press(move || {
                if frozen.with(|v| v.is_some()) {
                    frozen.set(None)
                } else {
                    frozen.set(Some(output.get_untracked()))
                }
            })
        }))
        .child(dynamic(move || {
            button(if copied.get() {
                t!("copied")
            } else {
                t!("copyLogs")
            })
            .variant(ButtonVariant::Secondary)
            .disabled(move || copied.get() || output.with(String::is_empty))
            .on_press(move || {
                let answer = set_clipboard_text(output.get_untracked());
                spawn(async move {
                    if matches!(answer.await, ClipboardWrite::Failed) {
                        manager.notify(t!("copyFailed"));
                    } else {
                        copied.set(true);
                    }
                });
            })
        }))
        .child(
            button(t!("clearLogs"))
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    manager.clear_logs(id);
                    follow.set(true);
                    if frozen.with(|v| v.is_some()) {
                        frozen.set(Some(String::new()))
                    }
                }),
        )
}

fn log_output(output: Memo<String>, follow: Signal<bool>) -> impl IntoElement {
    let handle = element_ref();
    effect(move || {
        output.with(|_| ());
        if follow.get_untracked() {
            request_animation_frame(move |_| {
                if follow.get_untracked() {
                    handle.scroll_to_end(false);
                }
            });
        }
    });
    scroll()
        .element_ref(&handle)
        .flex_1()
        .min_h(px(0.))
        .rounded(px(radius::XL))
        .overflow_hidden()
        .bg(rgb(0x171921))
        .on_scroll(move |e: &ScrollEvent| {
            follow.set(e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - 24.)
        })
        .child(
            text(move || {
                let value = output.get();
                if value.is_empty() {
                    t!("waitingOutput")
                } else {
                    value
                }
            })
            .on_layout(move |_: &nsh_core::Bounds<nsh_core::Points>| {
                if follow.get_untracked() {
                    handle.scroll_to_end(false);
                }
            })
            .selectable(true)
            .p(px(spacing::MD))
            .font_family(format!("{}, {}", font::MONO, font::CJK))
            .text_size(px(13.))
            .text_color(rgb(0xe4e7ef)),
        )
}

fn command_input(settings: Settings, manager: InstanceManager, id: InstanceId) -> View {
    let command = signal(String::new());
    let running = computed(move || matches!(manager.state(id), InstanceState::Running(_)));
    let send = move || {
        let line = command.get_untracked();
        if !running.get_untracked() || line.trim().is_empty() {
            return;
        }
        match manager.send(id, &line) {
            Ok(()) => command.set(String::new()),
            Err(message) => manager.notify(message),
        }
    };
    view()
        .flex_row()
        .items_center()
        .gap(px(spacing::SM))
        .child(
            view().flex_1().min_w(px(0.)).child(
                input(command)
                    .label(t!("command"))
                    .placeholder(t!("commandPlaceholder"))
                    .disabled(move || !running.get())
                    .on_submit(send),
            ),
        )
        .child(
            button(t!("sendCommand"))
                .brand(brand(settings))
                .disabled(move || !running.get() || command.with(|s| s.trim().is_empty()))
                .on_press(send),
        )
}
