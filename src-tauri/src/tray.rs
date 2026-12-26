use tauri::{
    AppHandle, Emitter, Manager,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow},
};

fn open_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        // The widget is shown through Win32 without activation at startup.
        if let Ok(handle) = window.hwnd() {
            let hwnd = HWND(handle.0 as *mut _);
            unsafe {
                if IsIconic(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                }
                let _ = SetForegroundWindow(hwnd);
            }
        }
        if let Err(error) = window.emit("stack-dock-settings", ()) {
            eprintln!("[StackDock] Could not open settings: {error}");
        }
    }
}

// The frontend supplies the translated labels after its settings listener is ready.
#[tauri::command]
pub fn sync_tray_menu(app: AppHandle, settings: String, exit: String) -> tauri::Result<()> {
    let settings = MenuItem::with_id(&app, "tray-settings", settings, true, None::<&str>)?;
    let exit = MenuItem::with_id(&app, "tray-exit", exit, true, None::<&str>)?;
    let menu = Menu::with_items(&app, &[&settings, &exit])?;
    if let Some(tray) = app.tray_by_id("stack-dock") {
        return tray.set_menu(Some(menu));
    }

    let mut tray = TrayIconBuilder::with_id("stack-dock")
        .tooltip("StackDock")
        .menu(&menu)
        .show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_menu_event(|app, event| match event.id().as_ref() {
        "tray-settings" => open_settings(app),
        "tray-exit" => crate::native_shortcuts::exit_stack_dock(app.clone()),
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            open_settings(tray.app_handle());
        }
    })
    .build(&app)?;
    Ok(())
}
