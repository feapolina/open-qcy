use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Normal,
    Barulho,
    #[default]
    Adaptavel,
    Transparencia,
}

impl Mode {
    pub const ALL: [Self; 4] = [Self::Normal, Self::Barulho, Self::Adaptavel, Self::Transparencia];

    pub fn next(self) -> Self {
        match self {
            Self::Normal => Self::Barulho,
            Self::Barulho => Self::Adaptavel,
            Self::Adaptavel => Self::Transparencia,
            Self::Transparencia => Self::Normal,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Barulho => "barulho",
            Self::Adaptavel => "adaptavel",
            Self::Transparencia => "transparencia",
        }
    }

    pub fn bytes(self) -> [u8; 3] {
        match self {
            Self::Normal => [2, 0, 0],
            Self::Barulho => [1, 1, 2],
            Self::Adaptavel => [1, 5, 0],
            Self::Transparencia => [3, 1, 4],
        }
    }
}

#[derive(Default)]
pub struct LowBatteryAlert {
    sent: bool,
}

impl LowBatteryAlert {
    pub fn update(&mut self, enabled: bool, battery: Option<u8>) -> bool {
        if !enabled || battery.is_some_and(|level| level > 20) {
            self.sent = false;
        } else if battery.is_some() && !self.sent {
            self.sent = true;
            return true;
        }
        false
    }
}

pub fn packet(sequence: u8, payload: &[u8]) -> Vec<u8> {
    encode_request(0xff, sequence, payload)
}

pub fn encode_request(opcode: u8, sequence: u8, payload: &[u8]) -> Vec<u8> {
    let mut packet = vec![0xfe, 0xdc, 0xba, 0xc0, opcode];
    packet.extend_from_slice(&((payload.len() + 1) as u16).to_be_bytes());
    packet.push(sequence);
    packet.extend_from_slice(payload);
    packet.push(0xef);
    packet
}

pub fn decode(buffer: &mut Vec<u8>, sequence: u8) -> Result<Option<Vec<u8>>, String> {
    decode_response(buffer, 0xff, sequence)
}

pub fn decode_response(
    buffer: &mut Vec<u8>,
    opcode: u8,
    sequence: u8,
) -> Result<Option<Vec<u8>>, String> {
    while buffer.len() >= 3 {
        if buffer[..3] != [0xfe, 0xdc, 0xba] {
            return Err("Cabeçalho RCSP inválido.".into());
        }
        if buffer.len() < 7 {
            break;
        }
        let length = u16::from_be_bytes([buffer[5], buffer[6]]) as usize;
        if !(1..=1024).contains(&length) {
            return Err("Comprimento RCSP inválido.".into());
        }
        let size = length + 8;
        if buffer.len() < size {
            break;
        }
        let frame: Vec<_> = buffer.drain(..size).collect();
        if frame[size - 1] != 0xef {
            return Err("Terminador RCSP inválido.".into());
        }
        if frame[3] & 0x80 != 0 || frame[4] != opcode {
            continue;
        }
        if length < 2 {
            return Err("Resposta RCSP incompleta.".into());
        }
        if frame[8] != sequence {
            continue;
        }
        if frame[7] != 0 {
            return Err(format!("Fone recusou comando: status {}.", frame[7]));
        }
        return Ok(Some(frame[9..size - 1].to_vec()));
    }
    Ok(None)
}

fn adv_attribute(mut payload: &[u8], id: u8) -> Option<&[u8]> {
    while let Some((&length, rest)) = payload.split_first() {
        let (attribute, remaining) = rest.split_at_checked(usize::from(length))?;
        match attribute {
            [kind, value @ ..] if *kind == id => return Some(value),
            [] => return None,
            _ => payload = remaining,
        }
    }
    None
}

pub fn parse_battery(payload: &[u8]) -> Option<u8> {
    let percentage = adv_attribute(payload, 0)?.first()? & 0x7f;
    (percentage <= 100).then_some(percentage)
}

pub fn game_mode_command(enabled: bool) -> [u8; 3] {
    [2, 5, if enabled { 2 } else { 1 }]
}

pub fn parse_game_mode(payload: &[u8]) -> Option<bool> {
    match adv_attribute(payload, 5)? {
        [1] => Some(false),
        [2] => Some(true),
        _ => None,
    }
}

pub fn parse_custom_game_mode(payload: &[u8]) -> Option<bool> {
    match payload {
        [9, 1, 1] => Some(true),
        [9, 1, 2] => Some(false),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub struct EqLayout {
    command: u8,
    bands: usize,
}

impl EqLayout {
    pub fn command(self) -> u8 {
        self.command
    }

    pub fn preset_command(self, id: u8) -> Option<Vec<u8>> {
        // QCY H3 preset curves documented by h3-control (gain and Q in hundredths).
        let (gain, bands): (i16, &[(u16, i16, u16)]) = match id {
            1 => (-550, &[(55, 250, 40), (220, -1100, 80), (500, 100, 70), (1800, 250, 100), (2800, 300, 80), (4500, 200, 130), (7500, 250, 120)]),
            2 => (-550, &[(55, -300, 40), (220, -1200, 120), (500, 100, 150), (1000, -100, 150), (1800, 200, 120), (2800, 350, 80), (7500, 300, 120)]),
            3 => (-500, &[(55, 600, 40), (220, -900, 120), (500, 100, 150), (1000, -100, 150), (1800, -350, 90), (2800, 0, 70), (7500, -400, 50)]),
            4 => (-550, &[(55, 550, 40), (220, -1000, 70), (500, 0, 70), (1000, -100, 150), (1800, 150, 70), (2800, 400, 80), (4500, 300, 70), (7500, 300, 70)]),
            5 => (-550, &[(55, -100, 70), (220, -1200, 120), (500, 100, 150), (1000, -100, 150), (1800, 200, 120), (2800, 200, 80), (7500, 200, 120)]),
            _ => return None,
        };
        let fillers = [55, 220, 500, 1000, 1800, 2800, 4500, 7500, 10000, 22000]
            .into_iter()
            .filter(|frequency| !bands.iter().any(|band| band.0 == *frequency))
            .map(|frequency| (frequency, 0, 70));
        let band_size = if self.command == 0x22 { 7 } else { 6 };
        let mut command = vec![self.command, (3 + self.bands * band_size) as u8, id];
        command.extend(gain.to_le_bytes());
        for (frequency, gain, q) in bands.iter().copied().chain(fillers).take(self.bands) {
            command.extend(frequency.to_le_bytes());
            command.extend(gain.to_le_bytes());
            command.extend(q.to_le_bytes());
            if band_size == 7 {
                command.push(2);
            }
        }
        Some(command)
    }
}

pub fn parse_eq_layout(payload: &[u8]) -> Option<(u8, EqLayout)> {
    let [command, length, id, _, _, data @ ..] = payload else { return None };
    let band_size = match command {
        0x20 => 6,
        0x22 => 7,
        _ => return None,
    };
    let bands = data.len() / band_size;
    if usize::from(*length) + 2 != payload.len()
        || data.len() % band_size != 0
        || !(1..=10).contains(&bands)
    {
        return None;
    }
    Some((*id, EqLayout { command: *command, bands }))
}

pub fn parse_mode(payload: &[u8]) -> Result<Option<Mode>, String> {
    let [0x17, 3, first, second, third] = payload else {
        return Err("Resposta ANC inválida.".into());
    };
    Ok(Mode::ALL
        .into_iter()
        .find(|mode| mode.bytes() == [*first, *second, *third]))
}
