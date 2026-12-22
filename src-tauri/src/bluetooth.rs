use crate::{
    protocol::{self, Mode},
    settings::Settings,
};
use btleplug::{
    api::{
        BDAddr, Central, Characteristic, Manager as _, Peripheral as _, ScanFilter,
        ValueNotification, WriteType,
    },
    platform::{Adapter, Manager, Peripheral},
};
use futures::{Stream, StreamExt};
use std::{pin::Pin, time::Duration};
use tokio::time::{sleep, timeout, Instant};
use uuid::Uuid;

const SERVICE: Uuid = Uuid::from_u128(0x0000a002_0000_1000_8000_00805f9b34fb);
const WRITE: Uuid = Uuid::from_u128(0x00000001_0000_1000_8000_00805f9b34fb);
const NOTIFY: Uuid = Uuid::from_u128(0x00000002_0000_1000_8000_00805f9b34fb);

pub struct Session {
    _adapter: Adapter,
    device: Peripheral,
    write: Characteristic,
    notifications: Pin<Box<dyn Stream<Item = ValueNotification> + Send>>,
    sequence: u8,
    buffer: Vec<u8>,
}

fn ble(error: impl std::fmt::Display) -> String {
    format!("Bluetooth LE: {error}")
}

async fn adapter() -> Result<Adapter, String> {
    Manager::new()
        .await
        .map_err(ble)?
        .adapters()
        .await
        .map_err(ble)?
        .into_iter()
        .next()
        .ok_or_else(|| "Nenhum adaptador Bluetooth encontrado.".into())
}

async fn find(adapter: &Adapter, address: Option<BDAddr>) -> Result<Peripheral, String> {
    if let Some(address) = address {
        if let Some(device) = adapter
            .peripherals()
            .await
            .map_err(ble)?
            .into_iter()
            .find(|device| device.address() == address)
        {
            return Ok(device);
        }
    }
    adapter
        .start_scan(ScanFilter::default())
        .await
        .map_err(ble)?;
    let result = async {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let mut named = Vec::new();
            for device in adapter.peripherals().await.map_err(ble)? {
                if let Some(address) = address {
                    if device.address() == address {
                        return Ok(device);
                    }
                } else if device.properties().await.map_err(ble)?.and_then(|properties| properties.local_name)
                    .is_some_and(|name| name.eq_ignore_ascii_case("QCY H3-APP")) {
                    named.push(device);
                }
            }
            if Instant::now() >= deadline {
                return match named.len() {
                    1 => Ok(named.remove(0)),
                    0 => Err("QCY H3 não encontrado. Ligue o fone perto do computador e tente novamente.".into()),
                    _ => Err("Mais de um QCY H3 encontrado. Informe o endereço BLE do seu fone.".into()),
                };
            }
            sleep(Duration::from_millis(400)).await;
        }
    }.await;
    let stopped = adapter.stop_scan().await.map_err(ble);
    result.and_then(|device| stopped.map(|()| device))
}

pub async fn discover() -> Result<String, String> {
    let adapter = adapter().await?;
    Ok(find(&adapter, None).await?.address().to_string())
}

async fn locate(address: BDAddr) -> Result<(Adapter, Peripheral), String> {
    #[cfg(windows)]
    {
        let direct = adapter().await?;
        let device = direct.add_peripheral(&address.into()).await.map_err(ble)?;
        match timeout(Duration::from_secs(12), device.connect()).await {
            Ok(Ok(())) => return Ok((direct, device)),
            Ok(Err(btleplug::Error::DeviceNotFound)) | Err(_) => {
                let _ = timeout(Duration::from_secs(2), device.disconnect()).await;
            }
            Ok(Err(error)) => return Err(ble(error)),
        }
    }

    let adapter = adapter().await?;
    let device = find(&adapter, Some(address)).await?;
    let result = timeout(Duration::from_secs(12), device.connect()).await;
    match result {
        Ok(Ok(())) => Ok((adapter, device)),
        result => {
            let _ = timeout(Duration::from_secs(2), device.disconnect()).await;
            Err(match result {
                Ok(Err(error)) => ble(error),
                _ => "Tempo esgotado ao conectar ao fone.".into(),
            })
        }
    }
}

impl Session {
    async fn start(settings: &Settings) -> Result<(Self, String), String> {
        let address = settings.validate()?;
        let (adapter, device) = locate(address).await?;
        let result = Self::initialize(&adapter, device.clone()).await;
        if result.is_err() {
            let _ = timeout(Duration::from_secs(5), device.disconnect()).await;
        }
        result
    }

    async fn initialize(adapter: &Adapter, device: Peripheral) -> Result<(Self, String), String> {
        timeout(Duration::from_secs(20), async {
            device.discover_services().await.map_err(ble)?;
            let chars = device.characteristics();
            let characteristic = |uuid| {
                chars
                    .iter()
                    .find(|item| item.service_uuid == SERVICE && item.uuid == uuid)
                    .cloned()
                    .ok_or_else(|| "Serviço GATT do QCY H3 não encontrado.".to_string())
            };
            let write = characteristic(WRITE)?;
            let notify = characteristic(NOTIFY)?;
            let notifications = device.notifications().await.map_err(ble)?;
            device.subscribe(&notify).await.map_err(ble)?;
            let mut session = Self {
                _adapter: adapter.clone(),
                device: device.clone(),
                write,
                notifications,
                sequence: rand::random(),
                buffer: Vec::new(),
            };
            let mode = session.read().await?;
            Ok((session, mode))
        })
        .await
        .unwrap_or_else(|_| Err("Tempo esgotado ao identificar o serviço BLE.".into()))
    }

    pub async fn open(settings: &Settings) -> Result<(Self, String), String> {
        let initial = Self::start(settings).await;
        #[cfg(target_os = "linux")]
        let initial = match initial {
            Err(_) if audio_connected(settings).await => {
                let disconnected = audio_command(settings, "disconnect").await;
                let result = match disconnected {
                    Ok(text) if !text.contains("Failed") => {
                        sleep(Duration::from_secs(1)).await;
                        Self::start(settings).await
                    }
                    Ok(text) => Err(text),
                    Err(error) => Err(error),
                };
                if let Err(error) = audio_command(settings, "connect").await.and_then(|text| {
                    if text.contains("Failed") {
                        Err(text)
                    } else {
                        Ok(())
                    }
                }) {
                    if let Ok((session, _)) = result {
                        session.close().await;
                    }
                    return Err(format!(
                        "Reconecte o áudio nas configurações Bluetooth. {error}"
                    ));
                }
                result
            }
            result => result,
        };
        let (mut session, mut mode) = initial?;
        if settings.restore && mode != mode_id(settings.preferred_mode) {
            mode = match session.apply(settings.preferred_mode).await {
                Ok(mode) => mode,
                Err(error) => {
                    session.close().await;
                    return Err(error);
                }
            };
        }
        Ok((session, mode))
    }

    async fn request(&mut self, opcode: u8, payload: &[u8]) -> Result<Vec<u8>, String> {
        self.sequence = self.sequence.wrapping_add(1);
        let packet = protocol::encode_request(opcode, self.sequence, payload);
        timeout(
            Duration::from_secs(10),
            self.device
                .write(&self.write, &packet, WriteType::WithoutResponse),
        )
        .await
        .map_err(|_| "Tempo esgotado ao enviar comando BLE.".to_string())?
        .map_err(ble)?;
        timeout(Duration::from_secs(6), async {
            loop {
                if let Some(reply) = protocol::decode_response(&mut self.buffer, opcode, self.sequence)? {
                    return Ok(reply);
                }
                let event = self
                    .notifications
                    .next()
                    .await
                    .ok_or("Conexão BLE encerrada.")?;
                if event.uuid == NOTIFY {
                    self.buffer.extend(event.value);
                }
            }
        })
        .await
        .unwrap_or_else(|_| Err("Tempo esgotado aguardando resposta do fone.".into()))
    }

    pub async fn read(&mut self) -> Result<String, String> {
        let reply = self.request(0xff, &[0xfe, 1, 0x17]).await?;
        Ok(match protocol::parse_mode(&reply)? {
            Some(mode) => mode_id(mode).into(),
            None => format!(
                "Desconhecido ({:02x} {:02x} {:02x})",
                reply[2], reply[3], reply[4]
            ),
        })
    }

    pub async fn battery(&mut self) -> Option<u8> {
        // RCSP GetADVInfo returns the headset battery in attribute 0.
        let reply = timeout(
            Duration::from_secs(2),
            self.request(0xc1, &[0, 0, 0x0d, 0x21]),
        )
        .await
        .ok()?
        .ok()?;
        protocol::parse_battery(&reply)
    }

    async fn read_game_mode(&mut self, custom: bool) -> Option<bool> {
        let (opcode, query): (u8, &[u8]) = if custom {
            (0xff, &[0xfe, 1, 9])
        } else {
            (0xc1, &[0, 0, 0, 0x20])
        };
        let reply = timeout(Duration::from_secs(2), self.request(opcode, query))
            .await.ok()?.ok()?;
        if custom {
            protocol::parse_custom_game_mode(&reply)
        } else {
            protocol::parse_game_mode(&reply)
        }
    }

    async fn game_mode_status(&mut self) -> Option<(bool, bool)> {
        if let Some(enabled) = self.read_game_mode(true).await {
            return Some((enabled, true));
        }
        self.read_game_mode(false).await.map(|enabled| (enabled, false))
    }

    pub async fn game_mode(&mut self) -> Option<bool> {
        self.game_mode_status().await.map(|(enabled, _)| enabled)
    }

    pub async fn toggle_game_mode(&mut self) -> Result<bool, String> {
        let (enabled, custom) = self.game_mode_status().await
            .ok_or("O fone não informou o estado do Game Mode.")?;
        let target = !enabled;
        if custom {
            self.request(0xff, &[9, 1, if target { 1 } else { 2 }]).await?;
        } else {
            self.request(0xc0, &protocol::game_mode_command(target)).await?;
        }
        if self.read_game_mode(custom).await != Some(target) {
            return Err("O fone não confirmou a mudança do Game Mode.".into());
        }
        Ok(target)
    }

    async fn read_eq(&mut self, command: u8) -> Result<Vec<u8>, String> {
        timeout(Duration::from_secs(2), self.request(0xff, &[0xfe, 1, command]))
            .await
            .map_err(|_| "Tempo esgotado ao consultar o equalizador.".to_string())?
    }

    async fn detect_eq(&mut self) -> Result<(u8, protocol::EqLayout), String> {
        let mut error = String::new();
        for command in [0x22, 0x20] {
            match self.read_eq(command).await {
                Ok(reply) => {
                    if let Some(eq) = protocol::parse_eq_layout(&reply) {
                        return Ok(eq);
                    }
                    error = format!("Resposta EQ 0x{command:02X} incompatível ({} bytes).", reply.len());
                }
                Err(cause) => error = format!("Consulta EQ 0x{command:02X}: {cause}"),
            }
        }
        Err(error)
    }

    pub async fn eq_preset(&mut self) -> Result<u8, String> {
        self.detect_eq().await.map(|(preset, _)| preset)
    }

    pub async fn apply_eq(&mut self, preset: u8) -> Result<u8, String> {
        let (_, layout) = self.detect_eq().await?;
        let command = layout.preset_command(preset).ok_or("Preset de EQ inválido.")?;
        self.request(0xff, &command).await
            .map_err(|error| format!("Falha ao enviar o preset de EQ. {error}"))?;
        let confirmed = self.read_eq(layout.command()).await
            .map_err(|error| format!("O preset foi enviado, mas a confirmação falhou. {error}"))?;
        if confirmed != command {
            return Err("O fone não confirmou o preset de EQ.".into());
        }
        Ok(preset)
    }

    pub async fn apply(&mut self, mode: Mode) -> Result<String, String> {
        let mut command = vec![0x17, 3];
        command.extend(mode.bytes());
        self.request(0xff, &command).await?;
        let actual = self.read().await?;
        if actual != mode_id(mode) {
            return Err(format!("O fone retornou {actual} ao confirmar o modo."));
        }
        Ok(actual)
    }

    pub async fn close(self) {
        let _ = timeout(Duration::from_secs(5), self.device.disconnect()).await;
    }
}

fn mode_id(mode: Mode) -> &'static str {
    match mode {
        Mode::Normal => "normal",
        Mode::Barulho => "barulho",
        Mode::Adaptavel => "adaptavel",
    }
}

#[cfg(target_os = "linux")]
async fn audio_command(settings: &Settings, action: &str) -> Result<String, String> {
    let mut command = tokio::process::Command::new("bluetoothctl");
    command
        .args([action, &settings.audio_address])
        .env("LC_ALL", "C")
        .kill_on_drop(true);
    let result = timeout(Duration::from_secs(15), command.output())
        .await
        .map_err(|_| "Tempo esgotado ao acessar o Bluetooth de áudio.".to_string())?
        .map_err(ble)?;
    if result.status.success() {
        Ok(String::from_utf8_lossy(&result.stdout).into_owned())
    } else {
        Err(format!(
            "bluetoothctl {action}: {}",
            String::from_utf8_lossy(&result.stderr)
        ))
    }
}

#[cfg(target_os = "linux")]
async fn audio_connected(settings: &Settings) -> bool {
    audio_command(settings, "info")
        .await
        .is_ok_and(|text| text.contains("Connected: yes"))
}
