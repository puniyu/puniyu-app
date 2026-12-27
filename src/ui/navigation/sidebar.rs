use super::Page;
use crate::{
    settings::Settings,
    ui::{
        components::logo,
        layout::{RAIL_WIDTH, drag_band, drawer_width, sidebar_width},
        theme::{brand, duration, paint, tint},
    },
};
use nsh_core::{
    AccessibilityState, LayoutAnimation, LayoutCurve, LayoutTransition,
    element::{LinkedSignal, desktop},
    prelude::*,
};
use puniyu_design::{
    icon,
    styles::{color, font, icon as icon_size, motion as timing, radius, spacing},
};

const ROW_HEIGHT: f32 = 46.;

pub(in crate::ui) fn menu_button(open: LinkedSignal<bool>, close: bool) -> View {
    let path = if close {
        "M6 6L18 18M18 6L6 18"
    } else {
        "M3 6H21M3 12H21M3 18H21"
    };
    view()
        .w(px(44.))
        .h(px(44.))
        .items_center()
        .justify_center()
        .rounded(px(radius::MD))
        .role(AccessibilityRole::Button)
        .label(move || {
            if close {
                t!("closeSidebar")
            } else {
                t!("openSidebar")
            }
        })
        .focusable(true)
        .cursor(Cursor::Pointer)
        .hover(|s| s.bg(paint(color::SURFACE_HOVER)))
        .focus_visible(|s| s.outline(px(2.)).outline_color(paint(color::FOCUS)))
        .on_press(move || open.set(!close))
        .child(icon("custom").path(path).size(puniyu_design::Size::Lg))
}

pub(in crate::ui) fn sidebar(
    settings: Settings,
    current: Signal<Page>,
    open: LinkedSignal<bool>,
    drawer: bool,
) -> View {
    let collapsed = move || !drawer && settings.sidebar_collapsed();
    let panel = view()
        .flex_shrink_0()
        .h_full()
        .overflow_hidden()
        .bg(paint(color::SURFACE))
        .border_r_1()
        .border_color(paint(color::BORDER));
    let panel = if drawer {
        panel.w(|| px(drawer_width())).pl_safe_area().py_safe_area()
    } else {
        panel
            .w(move || px(sidebar_width(settings)))
            .child(when(is_desktop, || {
                drag_band().ml(|| desktop::title_bar().left)
            }))
    };
    let brand = view()
        .flex_row()
        .items_center()
        .gap(px(spacing::SM))
        .px(px(spacing::XS))
        .h(px(48.))
        .overflow_hidden()
        .child(logo(48.))
        .child(when(
            move || !collapsed(),
            || {
                text("Puniyu")
                    .whitespace_nowrap()
                    .font_family(font::HEADING)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(font::SECTION.size))
            },
        ));
    let brand = if drawer {
        brand.child(view().flex_1()).child(menu_button(open, true))
    } else {
        brand
    };

    let panel = panel.child(
        view()
            .px(px(spacing::MD))
            .pt(px(spacing::MD))
            .gap(px(spacing::XL))
            .child(brand)
            .child(rows(settings, current, open, drawer, collapsed)),
    );
    if drawer {
        return panel;
    }
    panel
        .child(view().flex_1())
        .child(collapse_toggle(settings))
}

fn collapse_toggle(settings: Settings) -> View {
    let collapsed = move || settings.sidebar_collapsed();
    let label = move || {
        if collapsed() {
            t!("expandSidebar")
        } else {
            t!("collapseSidebar")
        }
    };
    view()
        .mx(px(spacing::MD))
        .border_t_1()
        .border_color(paint(color::BORDER))
        .py(px(spacing::MD))
        .child(
            sidebar_button(collapsed, label)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(!collapsed()),
                    ..Default::default()
                })
                .on_press(move || {
                    if !reduce_motion() {
                        animate_layout(LayoutAnimation {
                            create: Some(LayoutTransition {
                                delay_ms: 125.,
                                ..LayoutTransition::new(LayoutCurve::EaseOut, 100.)
                            }),
                            update: Some(LayoutTransition::new(
                                LayoutCurve::Bezier(timing::OVERLAY.easing),
                                timing::OVERLAY.duration_ms as f32,
                            )),
                            delete: Some(LayoutTransition::new(LayoutCurve::EaseOut, 80.)),
                        });
                    }
                    settings.set_sidebar_collapsed(!collapsed());
                })
                .child(dynamic(move || {
                    icon("custom").path(if collapsed() {
                        "M3 4H21V20H3ZM9 4V20M14 9L17 12L14 15"
                    } else {
                        "M3 4H21V20H3ZM9 4V20M17 9L14 12L17 15"
                    })
                }))
                .child(when(
                    move || !collapsed(),
                    || caption(|| t!("collapseSidebar")),
                )),
        )
}

fn rows(
    settings: Settings,
    current: Signal<Page>,
    open: LinkedSignal<bool>,
    drawer: bool,
    collapsed: impl Fn() -> bool + Copy + 'static,
) -> View {
    let item = move |page: Page| {
        let selected = move || current.get().destination() == page;
        sidebar_button(collapsed, move || page.title())
            .accessibility_state(move || AccessibilityState {
                selected: selected(),
                ..Default::default()
            })
            .on_press(move || {
                if drawer {
                    open.set(false);
                }
                if current.get() != page {
                    current.set(page);
                }
            })
            .child(icon("custom").path(page.path()))
            .child(when(
                move || !collapsed(),
                move || caption(move || page.title()),
            ))
    };
    let [x1, y1, x2, y2] = timing::NORMAL.easing;
    let highlight = view()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .w_full()
        .h(px(ROW_HEIGHT))
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .rounded(px(radius::LG))
        .bg(move || tint(settings))
        .justify_center()
        .items_end()
        .pr(px(spacing::XS))
        .transition_transform()
        .duration(|| duration(timing::NORMAL))
        .ease_bezier(x1, y1, x2, y2)
        .translate_y(move || px(current.get().menu_index() as f32 * (ROW_HEIGHT + spacing::XS)))
        .child(
            view()
                .w(px(4.))
                .h(px(18.))
                .rounded(px(2.))
                .bg(move || paint(brand(settings).primary)),
        );
    let mut navigation = view().relative().gap(px(spacing::XS)).child(highlight);
    for page in Page::MENU {
        navigation = navigation.child(item(page));
    }
    navigation
}

fn caption(label: impl Fn() -> String + 'static) -> Text {
    text(label)
        .whitespace_nowrap()
        .text_size(px(font::LABEL.size))
        .font_weight(FontWeight::SEMIBOLD)
}

fn sidebar_button(
    collapsed: impl Fn() -> bool + Copy + 'static,
    label: impl Fn() -> String + Copy + 'static,
) -> View {
    view()
        .flex_row()
        .w_full()
        .h(px(ROW_HEIGHT))
        .items_center()
        .gap(px(spacing::SM))
        .pl(move || {
            px(if collapsed() {
                (RAIL_WIDTH - 1. - 2. * spacing::MD - icon_size::MD) / 2.
            } else {
                spacing::MD
            })
        })
        .overflow_hidden()
        .window_drag(false)
        .rounded(px(radius::LG))
        .role(AccessibilityRole::Button)
        .label(label)
        .child(
            overlay()
                .hint(nsh_core::overlay::HINT_DELAY)
                .hint_open(move || (!collapsed()).then_some(false))
                .placement(Placement::Right)
                .offset(px(spacing::LG))
                .pointer_events(PointerEvents::None)
                .focusable(false)
                .child(
                    view()
                        .bg(paint(color::SURFACE_RAISED))
                        .border_1()
                        .border_color(paint(color::BORDER))
                        .rounded(px(radius::MD))
                        .shadow_md()
                        .p(px(spacing::SM))
                        .child(caption(label).text_color(paint(color::FOREGROUND))),
                ),
        )
        .transition_colors()
        .duration(|| duration(timing::FAST))
        .hover(|s| s.bg(paint(color::SURFACE_HOVER).opacity(0.55)))
        .active(|s| s.bg(paint(color::SURFACE_ACTIVE).opacity(0.75)))
        .focusable(true)
        .cursor(Cursor::Pointer)
        .focus_visible(|s| s.outline(px(2.)).outline_color(paint(color::FOCUS)))
}
