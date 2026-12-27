use super::{add_button, editor::Editor, emblem, hint};
use crate::{
    settings::Settings,
    ui::{
        components::{heading, logo},
        layout::{available_width, content_width, permanent},
        theme::{brand, paint},
    },
};
use nsh_core::{PointerEvents, prelude::*};
use puniyu_design::{
    icon,
    styles::{color, font, radius, spacing},
};
use std::f32::consts::TAU;

const STACK_WIDTH: f32 = 550.;

fn short() -> bool {
    window().height.0 < 690.
}

fn orbits(settings: Settings, diameter: f32) -> Painter {
    let pink = brand(settings).primary == color::PRIMARY;
    let scale = diameter / 220.;
    let mut p = Painter::new()
        .translate(diameter * 0.7, diameter * 0.7)
        .scale(scale, scale);
    let ink = if dark() { 0xffffff2b } else { 0xffffffab };
    for r in [119., 148.] {
        p = p
            .begin_path()
            .arc(0., 0., r, 0., TAU)
            .stroke_color(rgba(ink))
            .line_width(1.5)
            .stroke();
    }
    let accent = if pink { 0xed8db4 } else { 0x66b7ef };
    for (x, y, s, c) in [(-123., 33., 10., accent), (104., -58., 9., 0xffffff)] {
        p = p
            .save()
            .translate(x, y)
            .scale(s, s)
            .fill_color(rgb(c))
            .fill_svg("M0 -1 Q.13 -.13 1 0 Q.13 .13 0 1 Q-.13 .13 -1 0 Q-.13 -.13 0 -1Z")
            .restore();
    }
    for (x, y, r, c) in [
        (-111., -43., 3., 0xffbe65),
        (139., 51., 3., accent),
        (-124., 81., 3., 0xffffff),
    ] {
        p = p
            .begin_path()
            .arc(x, y, r, 0., TAU)
            .fill_color(rgb(c))
            .fill();
    }
    p
}

fn artwork(settings: Settings, diameter: f32) -> View {
    view()
        .w(px(diameter))
        .h(px(diameter))
        .flex_shrink_0()
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .child(
            canvas(move || orbits(settings, diameter))
                .absolute()
                .left(px(-0.2 * diameter))
                .top(px(-0.2 * diameter))
                .w(px(1.4 * diameter))
                .h(px(1.4 * diameter))
                .pointer_events(PointerEvents::None)
                .accessible(false),
        )
        .child(logo(diameter))
}

fn banner(settings: Settings) -> View {
    let pink = move || brand(settings).primary == color::PRIMARY;
    view()
        .w_full()
        .rounded(px(22.))
        .overflow_hidden()
        .bg_linear(deg(100.))
        .gradient_from(move || {
            if pink() {
                AdaptiveColor::rgb(0xffe7ed, 0x392732)
            } else {
                AdaptiveColor::rgb(0xe1f0ff, 0x202e43)
            }
        })
        .gradient_via(move || {
            if pink() {
                AdaptiveColor::rgb(0xffeee4, 0x412f38)
            } else {
                AdaptiveColor::rgb(0xe0f6fa, 0x233944)
            }
        })
        .gradient_to(move || {
            if pink() {
                AdaptiveColor::rgb(0xe8dfff, 0x302945)
            } else {
                AdaptiveColor::rgb(0xe3e1ff, 0x2d2c49)
            }
        })
}

fn hero(settings: Settings, editor: Editor) -> impl IntoElement {
    let layout = computed(move || {
        let (width, medium, large) = if permanent() {
            (available_width(), 950., 1100.)
        } else {
            (content_width(settings), 680., 820.)
        };
        let stacked = width < STACK_WIDTH;
        let (diameter, title_size, inset) = if stacked && short() {
            (92., 22., 0.)
        } else if stacked {
            (164., 27., 0.)
        } else if width < medium {
            (214., 30., 26.)
        } else if width < large {
            (244., 36., 36.)
        } else {
            (258., 42., 52.)
        };
        (stacked, short(), diameter, title_size, inset)
    });
    dynamic(move || {
        let (stacked, low, diameter, title_size, inset) = layout.get();
        let small = stacked && low;
        let diameter = if low && !stacked { 192. } else { diameter };
        let padding = if small { spacing::MD } else { spacing::XL };
        let mut copy = view().gap(px(if small { spacing::XS } else { spacing::SM }));
        if stacked {
            copy = copy.w_full().items_center().px(px(spacing::LG));
        }
        let copy = copy
            .child(heading(
                if stacked {
                    text(|| t!("appName")).text_center()
                } else {
                    text(|| t!("appName"))
                },
                font::Typography {
                    size: title_size,
                    ..font::TITLE
                },
                1,
            ))
            .child({
                let hint = hint(if is_desktop() {
                    "welcomeHint"
                } else {
                    "mobileWelcomeHint"
                });
                if stacked { hint.text_center() } else { hint }
            })
            .child(
                view()
                    .mt(px(if small {
                        0.
                    } else if stacked {
                        8.
                    } else {
                        20.
                    }))
                    .items_start()
                    .child(add_button(settings, editor)),
            );
        let artwork = artwork(settings, diameter);
        let base = banner(settings);
        if stacked {
            base.items_center()
                .py(px(padding))
                .gap(px(18.))
                .child(artwork)
                .child(copy)
        } else {
            base.flex_row()
                .items_center()
                .min_h(px(if low { 220. } else { 292. }))
                .child(view().flex_1().min_w(px(0.)).pl(px(inset)).child(copy))
                .child(view().w(relative(0.48)).items_center().child(artwork))
        }
    })
}

fn guide(settings: Settings, editor: Editor, local: bool) -> View {
    let (title, detail) = if local {
        ("localInstance", "localHint")
    } else {
        ("webConsole", "webHint")
    };
    let mut header = view()
        .flex_row()
        .items_center()
        .gap(px(spacing::MD))
        .child(emblem(settings, local))
        .child(
            text(move || t!(title))
                .flex_1()
                .min_w(px(0.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(font::COMPONENT.size)),
        );
    let mut body = view()
        .min_w(px(0.))
        .p(px(spacing::LG))
        .gap(px(spacing::SM))
        .rounded(px(radius::LG))
        .border_1()
        .border_color(paint(color::BORDER))
        .bg(paint(color::SURFACE));
    if is_desktop() {
        header = header.child(icon("custom").path("M4 12H20M13 5L20 12L13 19"));
        body = body
            .role(AccessibilityRole::Button)
            .label(move || t!(title))
            .focusable(true)
            .cursor(Cursor::Pointer)
            .hover(|s| {
                s.bg(paint(color::SURFACE_HOVER))
                    .border_color(paint(color::BORDER_CONTROL))
            })
            .active(|s| s.bg(paint(color::SURFACE_ACTIVE)))
            .focus_visible(|s| s.outline(px(2.)).outline_color(paint(color::FOCUS)))
            .on_press(move || editor.add(local));
    }
    body.child(header).child(hint(detail).text_pretty())
}

pub(super) fn welcome(settings: Settings, editor: Editor) -> View {
    let side_by_side = computed(move || is_desktop() && content_width(settings) >= STACK_WIDTH);
    view()
        .gap(|| px(if short() { spacing::LG } else { spacing::XL }))
        .child(hero(settings, editor))
        .child(dynamic(move || {
            let guides = view().gap(px(spacing::MD));
            let web = guide(settings, editor, false);
            if !is_desktop() {
                return guides.child(web);
            }
            let local = guide(settings, editor, true);
            if side_by_side.get() {
                guides
                    .flex_row()
                    .items_stretch()
                    .child(local.flex_1())
                    .child(web.flex_1())
            } else {
                guides.child(local).child(web)
            }
        }))
}
