use crate::{
    instance::InstanceManager,
    settings::Settings,
    ui::{self, CHROME_HEIGHT},
};
use nsh_core::{
    desktop::{TitleBarOptions, TitleBarStyle, WindowAttributes, WindowPosition},
    element::desktop,
    prelude::*,
};
use puniyu_design::{ButtonVariant, button, dialog, styles::spacing};

pub(crate) fn root() -> impl IntoElement {
    let settings = Settings::load();
    let manager = InstanceManager::load();
    let confirm = signal(false);
    let busy = signal(false);
    let request = move || {
        if busy.get_untracked() {
            return;
        }
        if manager.has_active() {
            confirm.set(true);
        } else {
            desktop::quit();
        }
    };
    let mut title_bar = TitleBarOptions::default();
    title_bar.style = TitleBarStyle::Hidden;
    title_bar.height = Some(px(CHROME_HEIGHT));
    let mut attributes = WindowAttributes::default();
    attributes.min_size = Some(Some(size(px(800.), px(600.))));
    attributes.title_bar = Some(title_bar);
    if is_desktop() {
        attributes.close_on_press = Some(false);
        desktop::on_quit_request(request);
        effect(move || {
            if busy.get() {
                spawn(async move {
                    manager.shutdown().await;
                    desktop::quit();
                });
            }
        });
    }
    let window = desktop::window()
        .id("main")
        .default_position(WindowPosition::Center)
        .title(|| t!("appName"))
        .default_size(size(px(1024.), px(768.)))
        .attributes(attributes)
        .content(move || {
            let shell = ui::shell(settings, manager);
            if is_desktop() {
                shell.child(quit_prompt(confirm, busy))
            } else {
                shell
            }
        });
    if is_desktop() {
        window.on_close_press(move |_| request())
    } else {
        window
    }
}

fn quit_prompt(confirm: Signal<bool>, busy: Signal<bool>) -> impl IntoElement {
    dynamic(move || {
        dialog(confirm, t!("quitTitle"))
            .before_close(move || async move {
                if busy.get_untracked() {
                    return false;
                }
                desktop::cancel_quit_request();
                true
            })
            .body(move |_| {
                text(move || {
                    if busy.get() {
                        t!("stopping")
                    } else {
                        t!("quitHint")
                    }
                })
            })
            .footer(move |close| {
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(spacing::SM))
                    .justify_end()
                    .child(
                        button(t!("cancel"))
                            .variant(ButtonVariant::Secondary)
                            .disabled(busy)
                            .on_press(move || close.close()),
                    )
                    .child(
                        button(t!("quitConfirm"))
                            .variant(ButtonVariant::Danger)
                            .disabled(busy)
                            .on_press(move || {
                                if !busy.get_untracked() {
                                    busy.set(true);
                                }
                            }),
                    )
            })
    })
}
