mod instances;
mod logs;
mod settings;

use super::navigation::Page;
use crate::{
    instance::{InstanceId, InstanceManager},
    settings::Settings,
};
use nsh_core::prelude::*;
use puniyu_design::styles::motion as timing;
use std::cell::Cell;

pub(super) fn content(settings: Settings, manager: InstanceManager, current: Signal<Page>) -> View {
    let log_id = signal(None::<InstanceId>);
    let previous = Cell::new(None);
    view()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .overflow_hidden()
        .child(dynamic(move || {
            let page = current.get();
            untracked(|| {
                let panel = page_panel(page, previous.replace(Some(page)));
                panel.child(match page {
                    Page::Instances => instances::page(settings, manager, move |id: InstanceId| {
                        log_id.set(Some(id));
                        current.set(Page::Logs);
                    })
                    .into_element(),
                    Page::Logs => logs::page(settings, manager, log_id, move || {
                        current.set(Page::Instances)
                    })
                    .into_element(),
                    Page::Settings => settings::page(settings).into_element(),
                })
            })
        }))
}

fn page_panel(page: Page, previous: Option<Page>) -> View {
    let panel = view().size_full();
    if let Some(last) = previous
        && last != page
        && !reduce_motion()
    {
        let offset = if page.transition_order() > last.transition_order() {
            8.
        } else {
            -8.
        };
        let transition = MotionSpec::new(
            KeyframeTiming::new(timing::NORMAL.duration_ms as f32).easing(Easing::EaseOut),
        )
        .values(MotionChannel::TranslateX, [offset, 0.])
        .values(MotionChannel::Opacity, [0.45, 1.]);
        panel.bind_motion(&motion().entering(transition))
    } else {
        panel
    }
}
