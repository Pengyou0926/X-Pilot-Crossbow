#![windows_subsystem = "windows"]

mod ops;

use serde::Deserialize;
use std::path::PathBuf;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::WindowBuilder;
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use wry::{WebContext, WebViewBuilder};

const UI_HTML: &str = include_str!("ui.html");

#[derive(Debug)]
enum UserEvent {
    Drag,
    Minimize,
    Close,
    Browse(String),
    Install(ops::InstallOptions),
    Uninstall { delete_app_data: bool },
    Launch(String),
    Ready,
    SetDir(String),
    Progress(u8, String),
    InstallDone(String),
    UninstallDone,
    Error(String),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "camelCase")]
enum IpcMessage {
    Ready,
    Drag,
    Minimize,
    Close,
    Browse {
        #[serde(default, rename = "currentDir")]
        current_dir: String,
    },
    Install {
        #[serde(rename = "installDir")]
        install_dir: String,
        #[serde(rename = "desktopShortcut")]
        desktop_shortcut: bool,
        #[serde(rename = "startMenuShortcut")]
        start_menu_shortcut: bool,
        #[serde(rename = "autoStart")]
        auto_start: bool,
        #[serde(rename = "autoStartCore")]
        auto_start_core: bool,
    },
    Uninstall {
        #[serde(rename = "deleteAppData")]
        delete_app_data: bool,
    },
    Launch {
        #[serde(rename = "installDir")]
        install_dir: String,
    },
}

fn apply_win11_rounded_border(hwnd: isize) {
    unsafe {
        let preference: u32 = DWMWCP_ROUND as u32;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&preference as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        // Subtle slate border (#CBD5E1 in COLORREF 0x00BBGGRR -> 0x00E1D5CB)
        let border_color: u32 = 0x00E1_D5CB;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_BORDER_COLOR as u32,
            (&border_color as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn is_uninstall_mode(args: &[String], exe_path: Option<&std::path::Path>) -> bool {
    if args.iter().any(|a| a == "--uninstall") {
        return true;
    }
    exe_path
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .is_some_and(|stem| stem.eq_ignore_ascii_case("uninstall"))
}

fn parse_auto_update_mode(args: &[String]) -> Option<Option<String>> {
    let mut is_auto = false;
    let mut override_dir = None;
    for arg in args.iter().skip(1) {
        if arg.eq_ignore_ascii_case("/p")
            || arg.eq_ignore_ascii_case("/s")
            || arg.eq_ignore_ascii_case("/update")
            || arg.eq_ignore_ascii_case("--silent")
            || arg.eq_ignore_ascii_case("--update")
        {
            is_auto = true;
        } else if arg.len() > 3 && arg[..3].eq_ignore_ascii_case("/d=") {
            let trimmed = arg[3..].trim();
            let unquoted = if trimmed.len() >= 2
                && trimmed.starts_with('"')
                && trimmed.ends_with('"')
            {
                &trimmed[1..trimmed.len() - 1]
            } else {
                trimmed
            };
            if !unquoted.trim().is_empty() {
                override_dir = Some(unquoted.trim().to_string());
            }
        }
    }
    if is_auto {
        Some(override_dir)
    } else {
        None
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--verify-payload") {
        match ops::verify_self_payload() {
            Ok(msg) => {
                println!("{msg}");
                std::process::exit(0);
            }
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
    }
    let current_exe = std::env::current_exe().ok();
    let uninstall_mode = is_uninstall_mode(&args, current_exe.as_deref());
    let initial_state = ops::detect_initial_state(uninstall_mode);
    if !uninstall_mode {
        if let Some(override_dir) = parse_auto_update_mode(&args) {
            let install_dir = override_dir.unwrap_or_else(|| initial_state.install_dir.clone());
            let opts = ops::InstallOptions {
                install_dir: install_dir.clone(),
                desktop_shortcut: true,
                start_menu_shortcut: true,
                auto_start: initial_state.auto_start,
                auto_start_core: initial_state.auto_start_core,
            };
            match ops::run_install(opts, |_, _| {}) {
                Ok(()) => {
                    let _ = ops::launch_installed_app(PathBuf::from(&install_dir).as_path());
                    std::process::exit(0);
                }
                Err(err) => {
                    let _ = std::fs::write(
                        std::env::temp_dir().join("xpliot-crossbow-update-error.log"),
                        &err,
                    );
                    eprintln!("{err}");
                    std::process::exit(1);
                }
            }
        }
    }
    let uninstall_dir = PathBuf::from(&initial_state.install_dir);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window_title = if uninstall_mode {
        "X-Pliot Crossbow 卸载程序"
    } else {
        "X-Pliot Crossbow 安装程序"
    };

    let window = WindowBuilder::new()
        .with_title(window_title)
        .with_inner_size(LogicalSize::new(620.0, 446.0))
        .with_resizable(false)
        .with_decorations(false)
        .with_visible(false)
        .build(&event_loop)
        .expect("build installer window");

    if let Some(monitor) = window
        .primary_monitor()
        .or_else(|| window.current_monitor())
    {
        let scale = monitor.scale_factor();
        let m_pos = monitor.position();
        let m_size = monitor.size();
        let w_phys = (620.0 * scale) as i32;
        let h_phys = (446.0 * scale) as i32;
        let x = m_pos.x + (m_size.width as i32 - w_phys) / 2;
        let y = m_pos.y + (m_size.height as i32 - h_phys) / 2;
        window.set_outer_position(tao::dpi::PhysicalPosition::new(x, y));
    }

    apply_win11_rounded_border(window.hwnd());

    let wv2_data_dir = std::env::temp_dir().join("xpliot-crossbow-installer-wv2");
    let mut web_context = WebContext::new(Some(wv2_data_dir));

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_html(UI_HTML)
        .with_ipc_handler(move |req| {
            let Ok(msg) = serde_json::from_str::<IpcMessage>(req.body()) else {
                return;
            };
            let ev = match msg {
                IpcMessage::Ready => UserEvent::Ready,
                IpcMessage::Drag => UserEvent::Drag,
                IpcMessage::Minimize => UserEvent::Minimize,
                IpcMessage::Close => UserEvent::Close,
                IpcMessage::Browse { current_dir } => UserEvent::Browse(current_dir),
                IpcMessage::Install {
                    install_dir,
                    desktop_shortcut,
                    start_menu_shortcut,
                    auto_start,
                    auto_start_core,
                } => UserEvent::Install(ops::InstallOptions {
                    install_dir,
                    desktop_shortcut,
                    start_menu_shortcut,
                    auto_start,
                    auto_start_core,
                }),
                IpcMessage::Uninstall { delete_app_data } => {
                    UserEvent::Uninstall { delete_app_data }
                }
                IpcMessage::Launch { install_dir } => UserEvent::Launch(install_dir),
            };
            let _ = ipc_proxy.send_event(ev);
        })
        .build(&window)
        .expect("build installer webview");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(user_ev) => match user_ev {
                UserEvent::Ready => {
                    if let Ok(json) = serde_json::to_string(&initial_state) {
                        let _ = webview.evaluate_script(&format!("window.initInstaller({json});"));
                    }
                    window.set_visible(true);
                    window.set_focus();
                }
                UserEvent::Drag => {
                    let _ = window.drag_window();
                }
                UserEvent::Minimize => {
                    window.set_minimized(true);
                }
                UserEvent::Close => {
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::Browse(current_dir) => {
                    let p = proxy.clone();
                    std::thread::spawn(move || {
                        let mut dlg = rfd::FileDialog::new().set_title("选择安装位置");
                        let base = PathBuf::from(current_dir.trim());
                        if base.is_dir() {
                            dlg = dlg.set_directory(base);
                        } else if let Some(parent) = base.parent().filter(|d| d.is_dir()) {
                            dlg = dlg.set_directory(parent);
                        }
                        if let Some(folder) = dlg.pick_folder() {
                            let target = if folder
                                .file_name()
                                .is_some_and(|n| n.eq_ignore_ascii_case(ops::APP_NAME))
                            {
                                folder
                            } else {
                                folder.join(ops::APP_NAME)
                            };
                            let _ = p.send_event(UserEvent::SetDir(
                                target.to_string_lossy().into_owned(),
                            ));
                        }
                    });
                }
                UserEvent::SetDir(dir) => {
                    if let Ok(json) = serde_json::to_string(&dir) {
                        let _ = webview.evaluate_script(&format!("window.setInstallDir({json});"));
                    }
                }
                UserEvent::Install(opts) => {
                    let p = proxy.clone();
                    std::thread::spawn(move || {
                        let final_dir = opts.install_dir.clone();
                        let res = ops::run_install(opts, |pct, msg| {
                            let _ = p.send_event(UserEvent::Progress(pct, msg.to_string()));
                        });
                        match res {
                            Ok(()) => {
                                let _ = p.send_event(UserEvent::InstallDone(final_dir));
                            }
                            Err(err) => {
                                let _ = p.send_event(UserEvent::Error(err));
                            }
                        }
                    });
                }
                UserEvent::Uninstall { delete_app_data } => {
                    let p = proxy.clone();
                    let dir = uninstall_dir.clone();
                    std::thread::spawn(move || {
                        let res = ops::run_uninstall(&dir, delete_app_data, |pct, msg| {
                            let _ = p.send_event(UserEvent::Progress(pct, msg.to_string()));
                        });
                        match res {
                            Ok(()) => {
                                let _ = p.send_event(UserEvent::UninstallDone);
                            }
                            Err(err) => {
                                let _ = p.send_event(UserEvent::Error(err));
                            }
                        }
                    });
                }
                UserEvent::Launch(dir) => {
                    if let Err(err) = ops::launch_installed_app(PathBuf::from(dir).as_path()) {
                        if let Ok(json) = serde_json::to_string(&err) {
                            let _ =
                                webview.evaluate_script(&format!("window.onActionError({json});"));
                        }
                    } else {
                        *control_flow = ControlFlow::Exit;
                    }
                }
                UserEvent::Progress(pct, msg) => {
                    if let Ok(json) = serde_json::to_string(&msg) {
                        let _ =
                            webview.evaluate_script(&format!("window.onProgress({pct}, {json});"));
                    }
                }
                UserEvent::InstallDone(dir) => {
                    if let Ok(json) = serde_json::to_string(&dir) {
                        let _ = webview.evaluate_script(&format!("window.onInstallDone({json});"));
                    }
                }
                UserEvent::UninstallDone => {
                    let _ = webview.evaluate_script("window.onUninstallDone();");
                }
                UserEvent::Error(err) => {
                    if let Ok(json) = serde_json::to_string(&err) {
                        let _ = webview.evaluate_script(&format!("window.onActionError({json});"));
                    }
                }
            },
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{is_uninstall_mode, parse_auto_update_mode};
    use std::path::Path;

    #[test]
    fn uninstall_mode_triggers_for_flag_or_uninstall_exe_filename() {
        assert!(!is_uninstall_mode(
            &["setup.exe".into()],
            Some(Path::new(r"C:\Temp\X-Pliot Crossbow_1.0.0_x64-Setup.exe")),
        ));
        assert!(is_uninstall_mode(
            &["setup.exe".into(), "--uninstall".into()],
            Some(Path::new(r"C:\Temp\setup.exe")),
        ));
        assert!(is_uninstall_mode(
            &["uninstall.exe".into()],
            Some(Path::new(r"D:\Crossbow\uninstall.exe")),
        ));
        assert!(is_uninstall_mode(
            &["UNINSTALL.EXE".into()],
            Some(Path::new(r"D:\Crossbow\UNINSTALL.EXE")),
        ));
    }

    #[test]
    fn auto_update_mode_parses_flags_and_optional_dir() {
        assert_eq!(parse_auto_update_mode(&["setup.exe".into()]), None);
        assert_eq!(
            parse_auto_update_mode(&["setup.exe".into(), "/P".into(), "/UPDATE".into()]),
            Some(None),
        );
        assert_eq!(
            parse_auto_update_mode(&[
                "setup.exe".into(),
                "/S".into(),
                "/D=D:\\Crossbow".into(),
            ]),
            Some(Some(r"D:\Crossbow".into())),
        );
        assert_eq!(
            parse_auto_update_mode(&[
                "setup.exe".into(),
                "/p".into(),
                r#"/D="C:\Program Files\X-Pliot Crossbow""#.into(),
            ]),
            Some(Some(r"C:\Program Files\X-Pliot Crossbow".into())),
        );
    }
}
