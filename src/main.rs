#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

const APP_ID: &str = "com.puniyu.app";

fn main() -> impl std::process::Termination {
    env_logger::init();
    let root = platform::Root::of::<puniyu_app::App>()
        .app_id(APP_ID)
        .font(&include_bytes!("../assets/fonts/Nunito.ttf")[..])
        .font(&include_bytes!("../assets/fonts/NunitoSans.ttf")[..])
        .font(&include_bytes!("../assets/fonts/JetBrainsMono.ttf")[..])
        .font(&include_bytes!("../assets/fonts/NotoSansSC.ttf")[..])
        .application_json(r#"{"quitMode":"lastWindowClosed"}"#)
        .translations_json(concat!(
            r#"{"en":"#,
            include_str!("../locales/en.json"),
            r#","zh":"#,
            include_str!("../locales/zh.json"),
            "}"
        ));
    platform::run_app(
        platform::AppSource::Rust(root),
        platform::AppOptions {
            title: "puniyu".to_owned(),
            app_id: APP_ID.to_owned(),
            size: (1024, 768),
            #[cfg(target_os = "macos")]
            icon: Some("assets/icons/icon.png".into()),
            #[cfg(target_os = "windows")]
            icon: Some("assets/icons/icon.ico".into()),
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            single_instance: true,
            ..Default::default()
        },
    )
}
