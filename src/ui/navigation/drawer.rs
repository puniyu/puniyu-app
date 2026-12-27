use super::{Page, sidebar_panel};
use crate::settings::Settings;
use crate::ui::layout::{drawer_width, permanent};
use nsh_core::{
    element::{LinkedSignal, modal},
    prelude::*,
};
use puniyu_design::styles::{color, motion};

pub(in crate::ui) fn panel(
    settings: Settings,
    current: Signal<Page>,
    open: LinkedSignal<bool>,
) -> impl IntoElement {
    let shown = signal(false);
    let progress = animated_value(0.);
    let offset = animated_value(-drawer_width());
    let x = offset.mul(&progress.interpolate(&[0., 1.], &[1., 0.]));
    effect(move || offset.set(-drawer_width()));

    let state = computed(move || (open.get(), permanent(), reduce_motion()));
    let generation = stored(0_u64);
    effect(move || {
        let (requested, wide, reduced) = state.get();
        untracked(|| {
            let id = generation.get() + 1;
            generation.replace(id);
            if wide || reduced {
                let visible = requested && !wide;
                progress.set(if visible { 1. } else { 0. });
                shown.set(visible);
            } else if requested {
                shown.set(true);
                progress.timing(1., motion::OVERLAY.duration_ms as f32, Easing::EaseOut);
            } else if shown.get_untracked() {
                let end = progress.timing(0., motion::NORMAL.duration_ms as f32, Easing::EaseIn);
                spawn(async move {
                    if end.await && generation.get() == id && !open.get_untracked() {
                        shown.set(false);
                    }
                });
            }
        });
    });

    when(shown, move || {
        let close = move || open.set(false);
        let backdrop = view()
            .absolute()
            .inset_0()
            .bg(AdaptiveColor::new(
                rgba((color::OVERLAY.light << 8) | u32::from(color::OVERLAY_ALPHA_LIGHT)),
                rgba((color::OVERLAY.dark << 8) | u32::from(color::OVERLAY_ALPHA_DARK)),
            ))
            .bind_opacity(&progress)
            .pointer_events(PointerEvents::None);
        modal()
            .animation(ModalAnimation::None)
            .status_bar_translucent(true)
            .auto_focus(true)
            .close_on_escape(false)
            .close_on_swipe(false)
            .close_on_backdrop_press(false)
            .on_cancel(close)
            .child(
                view()
                    .w_full()
                    .h_full()
                    .flex_row()
                    .pointer_events(move || {
                        if open.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::BoxOnly
                        }
                    })
                    .child(backdrop)
                    .child(sidebar_panel(settings, current, open, true).bind_translate_x(&x))
                    .child(
                        view()
                            .flex_1()
                            .focusable(false)
                            .accessibility_elements_hidden(true)
                            .on_press(close),
                    ),
            )
    })
}
