mod drawer;
mod sidebar;

pub(super) use drawer::panel as drawer_panel;
pub(super) use sidebar::{menu_button, sidebar as sidebar_panel};

use super::layout::permanent;
use nsh_core::{
    element::{LinkedSignal, linked_signal},
    prelude::*,
};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Page {
    Instances,
    Logs,
    Settings,
}

impl Page {
    const MENU: [Self; 2] = [Self::Instances, Self::Settings];

    fn destination(self) -> Self {
        match self {
            Self::Logs => Self::Instances,
            page => page,
        }
    }

    fn menu_index(self) -> usize {
        Self::MENU
            .iter()
            .position(|&page| page == self.destination())
            .unwrap_or_default()
    }

    pub(super) fn transition_order(self) -> (usize, bool) {
        (self.menu_index(), self != self.destination())
    }

    pub(super) fn title(self) -> String {
        match self {
            Self::Instances => t!("myInstances"),
            Self::Logs => t!("logs"),
            Self::Settings => t!("appSettings"),
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Instances | Self::Logs => {
                "M3 3H10V13H3ZM14 3H21V9H14ZM3 17H10V21H3ZM14 13H21V21H14Z"
            }
            Self::Settings => {
                "M10 2H14L15 5L17 6L20 5L22 9L20 11V13L22 15L20 19L17 18L15 19L14 22H10L9 19L7 18L4 19L2 15L4 13V11L2 9L4 5L7 6L9 5ZM15 12A3 3 0 1 1 9 12A3 3 0 1 1 15 12Z"
            }
        }
    }
}

pub(super) fn drawer_state(current: Signal<Page>) -> LinkedSignal<bool> {
    let wide = computed(permanent);
    let open = linked_signal(move || {
        wide.get();
        false
    });
    if !is_desktop() {
        on_back_press(move || {
            if open.get() {
                open.set(false);
            } else if current.get() != Page::Instances {
                current.set(Page::Instances);
            } else {
                return false;
            }
            true
        });
    }
    open
}
