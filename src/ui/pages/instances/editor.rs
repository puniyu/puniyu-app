use super::{hint, launch_url};
use crate::{
    instance::{Instance, InstanceDraft, InstanceId, InstanceManager, LocalDraft},
    settings::Settings,
    ui::theme::{brand, paint},
};
use nsh_core::prelude::*;
use puniyu_design::{
    ButtonVariant, InputType, Size, button, dialog, input,
    styles::{color, font, spacing},
};
use std::path::Path;

const RELEASE: &str = "https://github.com/puniyu/backup/releases/tag/v0.9.0";

#[derive(Clone, Copy)]
pub(super) struct Editor {
    open: Signal<bool>,
    confirming: Signal<bool>,
    id: Signal<Option<InstanceId>>,
    local: Signal<bool>,
    name: Signal<String>,
    directory: Signal<String>,
    executable: Signal<String>,
    console: Signal<String>,
    error: Signal<String>,
    picking: Signal<bool>,
}

struct Picking(Signal<bool>);

impl Drop for Picking {
    fn drop(&mut self) {
        self.0.try_set(false);
    }
}

impl Editor {
    pub(super) fn new() -> Self {
        Self {
            open: signal(false),
            confirming: signal(false),
            id: signal(None),
            local: signal(false),
            name: signal(String::new()),
            directory: signal(String::new()),
            executable: signal(String::new()),
            console: signal(String::new()),
            error: signal(String::new()),
            picking: signal(false),
        }
    }

    pub(super) fn add(self, local: bool) {
        self.show(None, local && is_desktop());
    }

    pub(super) fn edit(self, item: Instance) {
        let local = is_desktop() && item.is_local();
        self.show(Some(item), local);
    }

    fn show(self, item: Option<Instance>, local: bool) {
        self.id.set(item.as_ref().map(|i| i.id));
        self.local.set(local);
        self.picking.set(false);
        let draft = item.map(|i| i.draft()).unwrap_or_default();
        self.name.set(draft.name);
        let fields = draft.local.unwrap_or_default();
        self.directory.set(fields.directory);
        self.executable.set(fields.executable);
        self.console.set(draft.console);
        self.error.set(String::new());
        self.open.set(true);
    }

    pub(super) fn remove(self, item: Instance) {
        self.id.set(Some(item.id));
        self.name.set(item.name);
        self.error.set(String::new());
        self.confirming.set(true);
    }

    fn fill_name(self) {
        if self.name.get_untracked().trim().is_empty()
            && let Some(name) = Path::new(self.directory.get_untracked().trim())
                .file_name()
                .and_then(|s| s.to_str())
        {
            self.name.set(name.to_owned());
        }
    }

    fn browse(self, folder: bool) {
        self.picking.set(true);
        let answer = if folder {
            file_dialog().open_folder()
        } else {
            file_dialog().open_file()
        };
        let picking = Picking(self.picking);
        spawn(async move {
            let result = answer.await;
            drop(picking);
            if self.open.try_get() != Some(true) {
                return;
            }
            match result {
                Ok(Some(path)) => {
                    self.error.set(String::new());
                    if let Some(value) = path.to_str() {
                        if folder {
                            self.directory.set(value.to_owned());
                            self.fill_name();
                        } else {
                            self.executable.set(value.to_owned());
                        }
                    } else {
                        self.error.set(t!("openFailed"));
                    }
                }
                Ok(None) => (),
                Err(message) => self.error.set(message),
            }
        });
    }

    fn save(self, manager: InstanceManager) {
        let local = self.local.get_untracked().then(|| {
            self.fill_name();
            LocalDraft {
                directory: self.directory.get_untracked(),
                executable: self.executable.get_untracked(),
            }
        });
        match manager.save(
            self.id.get_untracked(),
            InstanceDraft {
                name: self.name.get_untracked(),
                local,
                console: self.console.get_untracked(),
            },
        ) {
            Ok(_) => self.open.set(false),
            Err(message) => self.error.set(message),
        }
    }

    fn field(self, key: &'static str, placeholder: &'static str, value: Signal<String>) -> View {
        let mut control = input(value)
            .label(t!(key))
            .placeholder(t!(placeholder))
            .on_change(move |s| {
                value.set(s);
                self.error.set(String::new());
            });
        let folder = key == "workingDirectory";
        if folder {
            control = control.on_blur(move || self.fill_name());
        } else if key == "consoleUrl" {
            control = control.kind(InputType::Url);
        }
        let mut row = view()
            .flex_row()
            .items_center()
            .gap(px(spacing::SM))
            .child(view().flex_1().min_w(px(0.)).child(control));
        if folder || key == "executable" {
            row = row.child(
                button(t!("browse"))
                    .aria_label(format!("{} · {}", t!("browse"), t!(key)))
                    .disabled(self.picking)
                    .variant(ButtonVariant::Secondary)
                    .on_press(move || self.browse(folder)),
            );
        }
        view()
            .gap(px(spacing::XS))
            .child(
                text(move || {
                    if key == "instanceName" || folder || (key == "consoleUrl" && !self.local.get())
                    {
                        format!("{} *", t!(key))
                    } else {
                        t!(key)
                    }
                })
                .text_size(px(font::LABEL.size))
                .font_weight(FontWeight::SEMIBOLD),
            )
            .child(row)
    }

    fn profile_modes(self, settings: Settings) -> View {
        let mut modes = view().flex_row().flex_wrap().gap(px(spacing::SM));
        for (local, key) in [(true, "localInstance"), (false, "webConsole")] {
            modes = modes.child(
                button(t!(key))
                    .size(Size::Sm)
                    .brand(brand(settings))
                    .variant(if self.local.get() == local {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .on_press(move || {
                        self.local.set(local);
                        self.error.set(String::new());
                    }),
            );
        }
        modes
    }

    fn local_fields(self, manager: InstanceManager) -> View {
        view()
            .gap(px(spacing::MD))
            .child(self.field("workingDirectory", "directoryPlaceholder", self.directory))
            .child(self.field("executable", "executablePlaceholder", self.executable))
            .child(
                view().gap(px(spacing::XS)).child(hint("trustHint")).child(
                    view().items_start().child(
                        button(t!("releaseLink"))
                            .size(Size::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_press(move || launch_url(manager, RELEASE.into())),
                    ),
                ),
            )
    }

    fn form(self, settings: Settings, manager: InstanceManager) -> View {
        let mut body = view()
            .gap(px(spacing::MD))
            .font_family(format!("{}, {}", font::SANS, font::CJK))
            .text_color(paint(color::FOREGROUND));
        if is_desktop() {
            body = body.child(dynamic(move || self.profile_modes(settings)));
        }
        body.child(self.field("instanceName", "namePlaceholder", self.name))
            .child(when(
                move || self.local.get(),
                move || self.local_fields(manager),
            ))
            .child(self.field("consoleUrl", "consolePlaceholder", self.console))
            .child(when(move || !self.local.get(), || hint("webHint")))
    }

    fn footer(self, settings: Settings, manager: InstanceManager, remove: bool) -> View {
        view()
            .w_full()
            .gap(px(spacing::SM))
            .child(dynamic(move || {
                let message = self.error.get();
                (!message.is_empty()).then(|| {
                    text(message)
                        .text_size(px(font::BODY.size))
                        .text_color(paint(color::DANGER_FOREGROUND))
                })
            }))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(spacing::SM))
                    .child(
                        button(t!("cancel"))
                            .disabled(self.picking)
                            .variant(ButtonVariant::Secondary)
                            .on_press(move || {
                                if remove {
                                    self.confirming.set(false)
                                } else {
                                    self.open.set(false)
                                }
                            }),
                    )
                    .child(if remove {
                        button(t!("remove"))
                            .variant(ButtonVariant::Danger)
                            .on_press(move || {
                                if let Some(id) = self.id.get_untracked() {
                                    match manager.remove(id) {
                                        Ok(()) => self.confirming.set(false),
                                        Err(message) => self.error.set(message),
                                    }
                                }
                            })
                    } else {
                        button(t!("save"))
                            .brand(brand(settings))
                            .disabled(self.picking)
                            .on_press(move || self.save(manager))
                    }),
            )
    }

    pub(super) fn dialogs(self, settings: Settings, manager: InstanceManager) -> impl IntoElement {
        view()
            .absolute()
            .child(dynamic(move || {
                dialog(
                    self.open,
                    if self.id.get().is_some() {
                        t!("editInstance")
                    } else {
                        t!("addInstance")
                    },
                )
                .before_close(move || async move { !self.picking.get_untracked() })
                .body(move |_| self.form(settings, manager))
                .footer(move |_| self.footer(settings, manager, false))
            }))
            .child(dynamic(move || {
                dialog(self.confirming, t!("removeInstance"))
                    .body(move |_| {
                        view()
                            .gap(px(spacing::SM))
                            .child(text(move || self.name.get()).font_weight(FontWeight::SEMIBOLD))
                            .child(hint("removeHint"))
                    })
                    .footer(move |_| self.footer(settings, manager, true))
            }))
    }
}
