use nsh_core::{platform::Locale, prelude::*, storage::Storage};

#[derive(Clone, Copy)]
pub(crate) struct Preference {
    key: &'static str,
    value: Signal<&'static str>,
    save_failed: Signal<bool>,
}

impl Preference {
    fn load(
        key: &'static str,
        fallback: &'static str,
        options: &[&'static str],
        save_failed: Signal<bool>,
    ) -> Self {
        let saved = Storage::get_item(key);
        let value = options
            .iter()
            .copied()
            .find(|v| Some(*v) == saved.as_deref())
            .unwrap_or(fallback);
        Self {
            key,
            value: signal(value),
            save_failed,
        }
    }

    pub(crate) fn get(self) -> &'static str {
        self.value.get()
    }

    pub(crate) fn select(self, value: &'static str) {
        if Storage::set_item(self.key, value).is_err() {
            self.save_failed.set(true);
            return;
        }
        self.save_failed.set(false);
        self.value.set(value);
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Settings {
    pub(crate) language: Preference,
    pub(crate) theme: Preference,
    pub(crate) mode: Preference,
    sidebar_collapsed: Preference,
    save_failed: Signal<bool>,
}

impl Settings {
    pub(crate) fn load() -> Self {
        let save_failed = signal(false);
        let settings = Self {
            save_failed,
            language: Preference::load("language", "system", &["zh", "en"], save_failed),
            theme: Preference::load("themeId", "pink", &["blue"], save_failed),
            sidebar_collapsed: Preference::load(
                "sidebarCollapsed",
                "false",
                &["true"],
                save_failed,
            ),
            mode: Preference::load("themeMode", "system", &["light", "dark"], save_failed),
        };
        effect(move || {
            set_locale(match settings.language.get() {
                "system" => None,
                tag => Locale::parse(tag),
            })
        });
        effect(move || {
            set_color_scheme(match settings.mode.get() {
                "dark" => Appearance::Dark,
                "light" => Appearance::Light,
                _ => Appearance::System,
            })
        });
        settings
    }

    pub(crate) fn sidebar_collapsed(self) -> bool {
        self.sidebar_collapsed.get() == "true"
    }

    pub(crate) fn set_sidebar_collapsed(self, collapsed: bool) {
        self.sidebar_collapsed
            .select(if collapsed { "true" } else { "false" });
    }

    pub(crate) fn save_failed(self) -> bool {
        self.save_failed.get()
    }
}
