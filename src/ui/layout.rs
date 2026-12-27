use crate::settings::Settings;
use nsh_core::{element::desktop, prelude::*};
use puniyu_design::styles::spacing;

pub(crate) const CHROME_HEIGHT: f32 = 38.;
pub(super) const RAIL_WIDTH: f32 = 80.;
pub(super) const MAX_CONTENT_WIDTH: f32 = 920.;

pub(super) fn available_width() -> f32 {
    let width = window().width.0;
    if is_desktop() {
        width
    } else {
        let insets = safe_area();
        width - insets.left.0 - insets.right.0
    }
}

pub(super) fn permanent() -> bool {
    is_desktop() || available_width() >= 800.
}

pub(super) fn drawer_width() -> f32 {
    (available_width() - 48.).min(300.) + safe_area().left.0
}

pub(super) fn sidebar_width(settings: Settings) -> f32 {
    if settings.sidebar_collapsed() {
        RAIL_WIDTH
    } else {
        (available_width() * 0.2).clamp(168., 212.)
    }
}

pub(super) fn gutter() -> f32 {
    if permanent() {
        (spacing::XL + (available_width() - 800.) / 28.).clamp(spacing::XL, spacing::XL2)
    } else {
        spacing::LG
    }
}

pub(super) fn content_width(settings: Settings) -> f32 {
    let sidebar = if permanent() {
        sidebar_width(settings)
    } else {
        0.
    };
    (available_width() - sidebar - 2. * gutter()).clamp(0., MAX_CONTENT_WIDTH)
}

pub(super) fn page(title: &'static str, content: impl IntoElement) -> impl IntoElement {
    scroll()
        .key(title)
        .size_full()
        .min_h(px(0.))
        .role(AccessibilityRole::Region)
        .label(move || t!(title))
        .child(
            view()
                .w_full()
                .items_center()
                .px(|| px(gutter()))
                .pt(|| {
                    px(if is_desktop() && window().height.0 < 680. {
                        spacing::XS
                    } else if !permanent() && window().height.0 >= 690. {
                        spacing::LG
                    } else {
                        spacing::MD
                    })
                })
                .pb(|| {
                    px(if permanent() && window().height.0 >= 710. {
                        spacing::XL2
                    } else if window().height.0 < 690. {
                        spacing::MD
                    } else {
                        spacing::LG
                    })
                })
                .child(view().w_full().max_w(px(MAX_CONTENT_WIDTH)).child(content)),
        )
}

pub(super) fn drag_band() -> View {
    view()
        .flex_shrink_0()
        .window_drag(true)
        .h(|| px(desktop::title_bar().top.0.max(CHROME_HEIGHT)))
}
