mod components;
mod layout;
mod navigation;
mod pages;
mod theme;

pub(crate) use layout::CHROME_HEIGHT;

use self::{
    layout::{drag_band, permanent},
    navigation::{Page, drawer_panel, drawer_state, menu_button, sidebar_panel},
    theme::paint,
};
use crate::{instance::InstanceManager, settings::Settings};
use nsh_core::{
    element::{LinkedSignal, desktop},
    prelude::*,
};
use puniyu_design::{
    ButtonVariant, FeedbackStatus, alert, button,
    styles::{color, font, spacing},
};

pub(crate) fn shell(settings: Settings, manager: InstanceManager) -> View {
    let current = signal(Page::Instances);
    let open = drawer_state(current);
    let content = pages::content(settings, manager, current);
    let main = view()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .child(when(is_desktop, || {
            drag_band().mr(|| desktop::title_bar().right)
        }))
        .child(when(|| !permanent(), move || mobile_header(current, open)))
        .child(save_failure(settings))
        .child(notice(manager))
        .child(content);
    let root = view()
        .font_family(format!("{}, {}", font::SANS, font::CJK))
        .size_full()
        .flex_row()
        .bg(paint(color::BACKGROUND))
        .text_color(paint(color::FOREGROUND))
        .child(when(permanent, move || {
            sidebar_panel(settings, current, open, false)
        }))
        .child(main);
    if is_desktop() {
        root
    } else {
        root.p_safe_area()
            .child(drawer_panel(settings, current, open))
    }
}

fn mobile_header(current: Signal<Page>, open: LinkedSignal<bool>) -> View {
    view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .h(px(52.))
        .px(px(spacing::SM))
        .gap(px(spacing::SM))
        .bg(paint(color::SURFACE))
        .border_b_1()
        .border_color(paint(color::BORDER))
        .child(menu_button(open, false))
        .child(
            text(move || current.get().title())
                .role(AccessibilityRole::Header)
                .accessibility_level(1)
                .font_family(format!("{}, {}", font::HEADING, font::CJK))
                .font_weight(FontWeight::BOLD)
                .text_size(px(font::COMPONENT.size)),
        )
}

fn save_failure(settings: Settings) -> impl IntoElement {
    dynamic(move || {
        settings.save_failed().then(|| {
            view()
                .flex_shrink_0()
                .px(px(spacing::LG))
                .pt(px(spacing::SM))
                .child(alert(t!("saveFailed")).status(FeedbackStatus::Danger))
        })
    })
}

fn notice(manager: InstanceManager) -> impl IntoElement {
    dynamic(move || {
        let message = manager.notice();
        (!message.is_empty()).then(|| {
            view()
                .flex_row()
                .items_center()
                .gap(px(spacing::SM))
                .px(px(spacing::LG))
                .pt(px(spacing::SM))
                .child(
                    scroll()
                        .flex_1()
                        .max_h(px(100.))
                        .child(alert(message).status(FeedbackStatus::Danger)),
                )
                .child(
                    button(t!("dismiss"))
                        .variant(ButtonVariant::Ghost)
                        .on_press(move || manager.clear_notice()),
                )
        })
    })
}
