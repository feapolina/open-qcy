#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(feature = "desktop")]
mod desktop {
    use open_qcy::{
        bluetooth::{self, Session},
        protocol::{LowBatteryAlert, Mode},
        settings::{self, Settings},
    };
    use std::time::Duration;
    use tauri::{menu::{Menu, MenuItem, PredefinedMenuItem}, tray::TrayIconBuilder, AppHandle, Emitter, Manager, State};
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    use tauri_plugin_notification::NotificationExt;
    use tokio::sync::Mutex;

    #[derive(Default)]
    struct Controller {
        session: Option<Session>,
        settings: Settings,
        status: Option<DeviceStatus>,
        low_battery: LowBatteryAlert,
    }

    #[derive(Clone, serde::Serialize)]
    struct DeviceStatus {
        mode: String,
        battery: Option<u8>,
        eq_preset: Option<u8>,
        game_mode: Option<bool>,
    }

    fn publish(app: &AppHandle, state: &mut Controller) {
        let battery = state.status.as_ref().and_then(|status| status.battery);
        let label = match (state.status.is_some(), battery) {
            (_, Some(level)) => format!("Bateria: {level}%"),
            (true, None) => "Bateria indisponível".into(),
            (false, None) => "Fone desconectado".into(),
        };
        if let Some(item) = app.try_state::<MenuItem<tauri::Wry>>() {
            let _ = item.set_text(&label);
        }
        if let Some(tray) = app.tray_by_id("qcy") {
            let _ = tray.set_tooltip(Some(format!("Open QCY · {label}")));
        }
        if state.low_battery.update(state.settings.battery_alert, battery) {
            if let Some(level) = battery {
                let _ = app.notification().builder().title("Bateria baixa · QCY H3")
                    .body(format!("O fone está com {level}% de carga.")).show();
            }
        }
        let _ = app.emit("qcy-status", &state.status);
    }

    impl DeviceStatus {
        async fn read(session: &mut Session, mode: String) -> Self {
            Self {
                mode,
                battery: session.battery().await,
                eq_preset: session.eq_preset().await.ok(),
                game_mode: session.game_mode().await,
            }
        }
    }

    #[tauri::command]
    fn load_settings() -> Result<Settings, String> {
        settings::load(&settings::path()?)
    }

    #[tauri::command]
    async fn discover() -> Result<String, String> {
        bluetooth::discover().await
    }

    #[tauri::command]
    async fn connect(
        settings: Settings,
        app: AppHandle,
        state: State<'_, Mutex<Controller>>,
    ) -> Result<DeviceStatus, String> {
        let mut state = state.lock().await;
        settings::save(&settings::path()?, &settings)?;
        if let Some(session) = state.session.take() {
            session.close().await;
        }
        state.status = None;
        publish(&app, &mut state);
        let (mut session, mode) = Session::open(&settings).await?;
        let status = DeviceStatus::read(&mut session, mode).await;
        state.session = Some(session);
        state.settings = settings;
        state.status = Some(status.clone());
        publish(&app, &mut state);
        Ok(status)
    }

    #[tauri::command]
    async fn refresh(
        mode: Option<Mode>,
        app: AppHandle,
        state: State<'_, Mutex<Controller>>,
    ) -> Result<DeviceStatus, String> {
        let mut state = state.lock().await;
        refresh_device(&app, &mut state, mode).await
    }

    async fn refresh_device(app: &AppHandle, state: &mut Controller, mode: Option<Mode>) -> Result<DeviceStatus, String> {
        let session = state.session.as_mut().ok_or("Conecte o fone primeiro.")?;
        let result = match mode {
            Some(mode) => session.apply(mode).await,
            None => session.read().await,
        };
        match result {
            Ok(actual) => {
                let status = DeviceStatus::read(session, actual).await;
                if let Some(mode) = mode {
                    let mut updated = state.settings.clone();
                    updated.preferred_mode = mode;
                    settings::save(&settings::path()?, &updated)?;
                    state.settings = updated;
                    let _ = app.emit("qcy-preferred", mode);
                }
                state.status = Some(status.clone());
                publish(app, state);
                Ok(status)
            }
            Err(error) => {
                if let Some(session) = state.session.take() {
                    session.close().await;
                }
                state.status = None;
                publish(app, state);
                Err(error)
            }
        }
    }

    #[tauri::command]
    async fn set_eq(preset: Option<u8>, state: State<'_, Mutex<Controller>>) -> Result<u8, String> {
        let mut state = state.lock().await;
        let session = state.session.as_mut().ok_or("Conecte o fone primeiro.")?;
        let result = match preset {
            Some(preset) => session.apply_eq(preset).await,
            None => session.eq_preset().await,
        };
        if let Some(status) = state.status.as_mut() {
            status.eq_preset = result.as_ref().ok().copied();
        }
        result
    }

    #[tauri::command]
    async fn toggle_game_mode(app: AppHandle, state: State<'_, Mutex<Controller>>) -> Result<bool, String> {
        let mut state = state.lock().await;
        toggle_game(&app, &mut state).await
    }

    async fn toggle_game(app: &AppHandle, state: &mut Controller) -> Result<bool, String> {
        let session = state.session.as_mut().ok_or("Conecte o fone primeiro.")?;
        let result = session.toggle_game_mode().await;
        if let Some(status) = state.status.as_mut() {
            status.game_mode = result.as_ref().ok().copied();
        }
        publish(app, state);
        result
    }

    #[tauri::command]
    async fn set_restore(restore: bool, state: State<'_, Mutex<Controller>>) -> Result<(), String> {
        let mut state = state.lock().await;
        let path = settings::path()?;
        let mut settings = settings::load(&path)?;
        settings.restore = restore;
        settings::save(&path, &settings)?;
        state.settings.restore = restore;
        Ok(())
    }

    #[tauri::command]
    async fn set_battery_alert(enabled: bool, app: AppHandle, state: State<'_, Mutex<Controller>>) -> Result<(), String> {
        let mut state = state.lock().await;
        let path = settings::path()?;
        let mut saved = settings::load(&path)?;
        saved.battery_alert = enabled;
        settings::save(&path, &saved)?;
        state.settings.battery_alert = enabled;
        publish(&app, &mut state);
        Ok(())
    }

    fn show_window(app: &AppHandle) {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }

    #[derive(Clone, Copy)]
    enum QuickAction {
        Ambient,
        Game,
    }

    fn quick_action(app: &AppHandle, action: QuickAction) {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let controller = app.state::<Mutex<Controller>>();
            let mut state = controller.lock().await;
            let result = match action {
                QuickAction::Ambient => {
                    let next = state.status.as_ref()
                        .and_then(|status| Mode::ALL.into_iter().find(|mode| mode.id() == status.mode))
                        .map_or(Mode::Normal, Mode::next);
                    refresh_device(&app, &mut state, Some(next)).await.map(|_| ())
                }
                QuickAction::Game => toggle_game(&app, &mut state).await.map(|_| ()),
            };
            if let Err(error) = result {
                let _ = app.emit("qcy-error", &error);
                let _ = app.notification().builder().title("Open QCY").body(error).show();
            }
        });
    }

    async fn poll_battery(app: AppHandle) {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let controller = app.state::<Mutex<Controller>>();
            let Ok(mut state) = controller.try_lock() else { continue };
            let Some(session) = state.session.as_mut() else { continue };
            if session.is_disconnected().await {
                state.session = None;
                state.status = None;
            } else {
                let battery = session.battery().await;
                if let Some(status) = state.status.as_mut() {
                    status.battery = battery;
                }
            }
            publish(&app, &mut state);
        }
    }

    fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
        let battery = MenuItem::with_id(app, "battery", "Fone desconectado", false, None::<&str>)?;
        let open = MenuItem::with_id(app, "open", "Abrir Open QCY", true, None::<&str>)?;
        let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
        let ambient = MenuItem::with_id(app, "ambient", "Alternar som ambiente", true, None::<&str>)?;
        let game = MenuItem::with_id(app, "game", "Alternar Game Mode", true, None::<&str>)?;
        for (shortcut, action, item, label) in [
            ("Ctrl+Alt+Shift+N", QuickAction::Ambient, &ambient, "Alternar som ambiente"),
            ("Ctrl+Alt+Shift+G", QuickAction::Game, &game, "Alternar Game Mode"),
        ] {
            if app.global_shortcut().on_shortcut(shortcut, move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    quick_action(app, action);
                }
            }).is_ok() {
                item.set_text(format!("{label} ({shortcut})"))?;
            }
        }
        let separator = PredefinedMenuItem::separator(app)?;
        let menu = Menu::with_items(app, &[&battery, &separator, &ambient, &game, &open, &quit])?;
        let tray = TrayIconBuilder::with_id("qcy").menu(&menu).tooltip("Open QCY · Fone desconectado")
            .on_menu_event(|app, event| match event.id().as_ref() {
                "open" => show_window(app),
                "quit" => app.exit(0),
                "ambient" => quick_action(app, QuickAction::Ambient),
                "game" => quick_action(app, QuickAction::Game),
                _ => {}
            });
        let tray = match app.default_window_icon() {
            Some(icon) => tray.icon(icon.clone()),
            None => tray,
        };
        tray.build(app)?;
        app.manage(battery);
        tauri::async_runtime::spawn(poll_battery(app.handle().clone()));
        Ok(())
    }

    pub fn run() {
        tauri::Builder::default()
            .plugin(tauri_plugin_single_instance::init(|app, _, _| show_window(app)))
            .plugin(tauri_plugin_global_shortcut::Builder::new().build())
            .plugin(tauri_plugin_notification::init())
            .manage(Mutex::new(Controller::default()))
            .setup(setup)
            .on_window_event(|window, event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            })
            .invoke_handler(tauri::generate_handler![
                load_settings,
                discover,
                connect,
                refresh,
                set_eq,
                toggle_game_mode,
                set_battery_alert,
                set_restore
            ])
            .build(tauri::generate_context!())
            .expect("Não foi possível abrir o Open QCY")
            .run(|app, event| {
                if matches!(event, tauri::RunEvent::Exit) {
                    tauri::async_runtime::block_on(async {
                        let state = app.state::<Mutex<Controller>>();
                        if let Ok(mut state) = state.try_lock() {
                            if let Some(session) = state.session.take() {
                                session.close().await;
                            }
                        };
                    });
                }
            });
    }
}

fn main() {
    #[cfg(feature = "desktop")]
    desktop::run();
}
