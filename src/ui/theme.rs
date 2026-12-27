use crate::settings::Settings;
use nsh_core::prelude::*;
use puniyu_design::styles::{
    color::{self, Brand, ColorPair},
    motion as timing,
};

pub(super) fn blue() -> Brand {
    Brand::from_primary(0x45bdf8)
}

pub(super) fn brand(settings: Settings) -> Brand {
    match settings.theme.get() {
        "blue" => blue(),
        _ => Brand::default(),
    }
}

pub(super) fn paint(pair: ColorPair) -> AdaptiveColor {
    AdaptiveColor::rgb(pair.light, pair.dark)
}

pub(super) fn tint(settings: Settings) -> AdaptiveColor {
    paint(if brand(settings).primary == color::PRIMARY {
        color::ACCENT_BACKGROUND
    } else {
        color::INFO_BACKGROUND
    })
}

pub(super) fn duration(transition: timing::Transition) -> f32 {
    if reduce_motion() {
        0.
    } else {
        transition.duration_ms as f32
    }
}
