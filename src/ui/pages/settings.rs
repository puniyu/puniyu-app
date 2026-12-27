use crate::{
    settings::{Preference, Settings},
    ui::{
        components::{heading, logo},
        layout::{self, content_width, permanent},
        theme::{blue, brand, duration, paint, tint},
    },
};
use nsh_core::{AccessibilityState, prelude::*};
use puniyu_design::{
    card, divider, icon,
    styles::{
        color::{self, Brand},
        font, motion as timing, radius, spacing,
    },
};

fn version() -> String {
    app_info()
        .and_then(|app| app.version)
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
}

const GLOBE: &str =
    "M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M3 12H21M12 3C6 8 6 16 12 21C18 16 18 8 12 3Z";

const PALETTE: &str = "M12 3A9 9 0 0 0 12 21C16 21 12 15 16 15H18C24 15 21 3 12 3ZM7 12H7.1M9 8H9.1M14 7H14.1M17 10H17.1";
const DISPLAY: &str = "M5 4H19Q21 4 21 6V15Q21 17 19 17H5Q3 17 3 15V6Q3 4 5 4ZM12 17V21M8 21H16";

fn section(title: &'static str, content: impl IntoElement) -> View {
    view()
        .gap(px(spacing::SM))
        .child(heading(text(move || t!(title)), font::SECTION, 2))
        .child(card(content))
}

fn choice(
    settings: Settings,
    preference: Preference,
    value: &'static str,
    label: &'static str,
    swatch: Option<Brand>,
) -> View {
    let selected = move || preference.get() == value;
    let background = move |hovered| {
        if selected() {
            if swatch.is_some() {
                tint(settings)
            } else {
                paint(color::SURFACE_RAISED)
            }
        } else if hovered {
            paint(color::SURFACE_HOVER)
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    let [x1, y1, x2, y2] = timing::FAST.easing;
    let mut target = view()
        .flex_1()
        .min_w(px(0.))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(spacing::SM))
        .min_h(|| px(if is_desktop() { 36. } else { 44. }))
        .role(AccessibilityRole::Button)
        .label(move || {
            if selected() {
                format!("{}, {}", t!(label), t!("selected"))
            } else {
                t!(label)
            }
        })
        .accessibility_state(move || AccessibilityState {
            selected: selected(),
            ..Default::default()
        })
        .focusable(true)
        .cursor(Cursor::Pointer)
        .focus_visible(|s| s.outline(px(2.)).outline_color(paint(color::FOCUS)))
        .transition_colors()
        .duration(|| duration(timing::FAST))
        .ease_bezier(x1, y1, x2, y2)
        .rounded(px(radius::MD))
        .border(px(1.))
        .border_color(move || {
            if selected() {
                paint(brand(settings).primary)
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .bg(move || background(false))
        .hover(move |s| s.bg(move || background(true)))
        .active(|s| s.bg(paint(color::SURFACE_ACTIVE)))
        .on_press(move || preference.select(value));
    if let Some(brand) = swatch {
        target = target.child(
            view()
                .w(px(20.))
                .h(px(20.))
                .rounded(px(10.))
                .bg(paint(brand.primary))
                .items_center()
                .justify_center()
                .child(when(selected, || {
                    text("✓")
                        .text_color(paint(color::PRIMARY_FOREGROUND))
                        .font_weight(FontWeight::BOLD)
                        .accessible(false)
                })),
        );
    }
    target.child(
        text(move || t!(label))
            .text_size(px(font::COMPACT.size))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(move || {
                paint(if selected() {
                    color::FOREGROUND
                } else {
                    color::FOREGROUND_SECONDARY
                })
            }),
    )
}

fn row(
    settings: Settings,
    preference: Preference,
    title: &'static str,
    description: &'static str,
    path: &'static str,
    options: impl IntoIterator<Item = (&'static str, &'static str, Option<Brand>)>,
    compact: bool,
) -> View {
    let mut header = view()
        .flex_row()
        .items_center()
        .gap(px(spacing::MD))
        .child(
            view()
                .w(px(40.))
                .h(px(40.))
                .rounded(px(radius::LG))
                .flex_shrink_0()
                .bg(move || tint(settings))
                .items_center()
                .justify_center()
                .child(icon("custom").path(path)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .child(heading(text(move || t!(title)), font::COMPONENT, 3))
                .child(
                    text(move || t!(description))
                        .text_size(px(font::COMPACT.size))
                        .line_height(px(20.))
                        .text_color(paint(color::FOREGROUND_SECONDARY)),
                ),
        );
    let mut layout = view().gap(px(spacing::MD));
    let mut controls = view()
        .flex_row()
        .role(AccessibilityRole::Group)
        .label(move || t!(title));
    let mut swatches = false;
    for (value, label, swatch) in options {
        swatches |= swatch.is_some();
        controls = controls.child(choice(settings, preference, value, label, swatch));
    }
    controls = if swatches {
        controls.gap(px(spacing::SM))
    } else {
        controls
            .p(px(spacing::XS))
            .rounded(px(radius::LG))
            .bg(paint(color::SURFACE_MUTED))
    };
    if !compact {
        layout = layout.flex_row().items_center().gap(move || {
            px((spacing::MD + (content_width(settings) - 550.) * 0.1).min(spacing::XL))
        });
        header = header.flex_1().min_w(px(0.));
        controls = controls
            .w(move || px((content_width(settings) * 0.43).clamp(245., 304.)))
            .flex_shrink_0();
    }
    layout.child(header).child(controls)
}

fn about() -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(spacing::MD))
        .child(logo(40.))
        .child(
            heading(text(|| t!("appName")), font::COMPONENT, 3)
                .flex_1()
                .min_w(px(0.)),
        )
        .child(
            text(format!("v{}", version()))
                .font_family(font::MONO)
                .text_size(px(font::CODE.size))
                .text_color(paint(color::FOREGROUND_SECONDARY)),
        )
}

pub(super) fn page(settings: Settings) -> impl IntoElement {
    let compact = computed(move || !permanent() && content_width(settings) < 550.);
    let language = dynamic(move || {
        row(
            settings,
            settings.language,
            "language",
            "languageDesc",
            GLOBE,
            [
                ("zh", "languageZhLocale", None),
                ("en", "languageEnLocale", None),
                ("system", "languageSystemLocale", None),
            ],
            compact.get(),
        )
    });
    let colors = dynamic(move || {
        row(
            settings,
            settings.theme,
            "themeColor",
            "themeColorDesc",
            PALETTE,
            [
                ("pink", "themePink", Some(Brand::default())),
                ("blue", "themeBlue", Some(blue())),
            ],
            compact.get(),
        )
    });
    let mode = dynamic(move || {
        row(
            settings,
            settings.mode,
            "themeMode",
            "themeModeDesc",
            DISPLAY,
            [
                ("light", "themeModeLight", None),
                ("dark", "themeModeDark", None),
                ("system", "themeModeSystem", None),
            ],
            compact.get(),
        )
    });
    layout::page(
        "setting",
        view()
            .gap(|| {
                px(if !is_desktop() {
                    spacing::LG
                } else if window().height.0 < 680. {
                    spacing::MD
                } else {
                    spacing::XL
                })
            })
            .child(when(permanent, || {
                heading(text(|| t!("setting")), font::TITLE, 1)
            }))
            .child(section("general", language))
            .child(section(
                "appearance",
                view()
                    .gap(px(spacing::LG))
                    .child(colors)
                    .child(divider())
                    .child(mode),
            ))
            .child(section("about", about())),
    )
}
