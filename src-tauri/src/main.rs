#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(feature = "desktop")]
mod desktop {
    use open_qcy::{
        bluetooth::{self, Session},
        protocol::Mode,
        settings::{self, Settings},
    };
    use tauri::{Manager, State};
    use tokio::sync::Mutex;

    #[derive(Default)]
    struct Controller {
        session: Option<Session>,
        settings: Settings,
    }

    #[derive(serde::Serialize)]
    struct DeviceStatus {
        mode: String,
        battery: Option<u8>,
        eq_preset: Option<u8>,
        game_mode: Option<bool>,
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
        state: State<'_, Mutex<Controller>>,
    ) -> Result<DeviceStatus, String> {
        let mut state = state.lock().await;
        settings::save(&settings::path()?, &settings)?;
        if let Some(session) = state.session.take() {
            session.close().await;
        }
        let (mut session, mode) = Session::open(&settings).await?;
        let status = DeviceStatus::read(&mut session, mode).await;
        state.session = Some(session);
        state.settings = settings;
        Ok(status)
    }

    #[tauri::command]
    async fn refresh(
        mode: Option<Mode>,
        state: State<'_, Mutex<Controller>>,
    ) -> Result<DeviceStatus, String> {
        let mut state = state.lock().await;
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
                }
                Ok(status)
            }
            Err(error) => {
                if let Some(session) = state.session.take() {
                    session.close().await;
                }
                Err(error)
            }
        }
    }

    #[tauri::command]
    async fn set_eq(preset: Option<u8>, state: State<'_, Mutex<Controller>>) -> Result<u8, String> {
        let mut state = state.lock().await;
        let session = state.session.as_mut().ok_or("Conecte o fone primeiro.")?;
        match preset {
            Some(preset) => session.apply_eq(preset).await,
            None => session.eq_preset().await,
        }
    }

    #[tauri::command]
    async fn toggle_game_mode(state: State<'_, Mutex<Controller>>) -> Result<bool, String> {
        let mut state = state.lock().await;
        let session = state.session.as_mut().ok_or("Conecte o fone primeiro.")?;
        session.toggle_game_mode().await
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

    pub fn run() {
        tauri::Builder::default()
            .manage(Mutex::new(Controller::default()))
            .invoke_handler(tauri::generate_handler![
                load_settings,
                discover,
                connect,
                refresh,
                set_eq,
                toggle_game_mode,
                set_restore
            ])
            .build(tauri::generate_context!())
            .expect("Não foi possível abrir o Open QCY")
            .run(|app, event| {
                if matches!(event, tauri::RunEvent::Exit) {
                    tauri::async_runtime::block_on(async {
                        let state = app.state::<Mutex<Controller>>();
                        if let Some(session) = state.lock().await.session.take() {
                            session.close().await;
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
