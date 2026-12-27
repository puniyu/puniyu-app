use super::theme::paint;
use crate::instance::InstanceState;
use nsh_core::prelude::*;
use puniyu_design::styles::{color, font};
use std::sync::LazyLock;

pub(super) fn logo(size: f32) -> impl IntoElement {
    static PNG: LazyLock<String> = LazyLock::new(|| {
        nsh_core::platform::clipboard::data_uri(
            "image/png",
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/icons/icon.png"
            )),
        )
    });
    image(PNG.as_str())
        .w(px(size))
        .h(px(size))
        .object_fit(nsh_core::ResizeMode::Contain)
        .flex_shrink_0()
        .accessible(false)
}

pub(super) fn heading(label: Text, style: font::Typography, level: u32) -> Text {
    label
        .selectable(true)
        .font_family(format!("{}, {}", font::HEADING, font::CJK))
        .text_size(px(style.size))
        .line_height(px(style.size * style.line_height))
        .font_weight(if style.weight >= 700 {
            FontWeight::BOLD
        } else {
            FontWeight::SEMIBOLD
        })
        .text_color(paint(color::FOREGROUND))
        .role(AccessibilityRole::Header)
        .accessibility_level(level)
}

pub(super) fn status_text(state: &InstanceState) -> String {
    match state {
        InstanceState::Running(pid) => format!("{} · {} {pid}", t!("running"), t!("pid")),
        InstanceState::Stopped => t!("stopped"),
        InstanceState::Stopping => t!("stopping"),
        InstanceState::Failed(_) => t!("failed"),
    }
}
