use clap::{Parser, Subcommand};
use open_qcy::{bluetooth, protocol::Mode, settings};
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Controle de ANC do QCY H3")]
struct Args {
    #[arg(long)]
    config: Option<PathBuf>,
    #[arg(long)]
    ble_address: Option<String>,
    #[arg(long)]
    audio_address: Option<String>,
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    Status,
    Set { mode: String },
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    match run(Args::parse()).await {
        Ok(actual) => {
            println!("ANC confirmado: {actual}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Erro: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn run(args: Args) -> Result<String, String> {
    let mode = match args.action {
        Action::Status => None,
        Action::Set { mode } => Some(match mode.as_str() {
            "normal" => Mode::Normal,
            "barulho" => Mode::Barulho,
            "adaptavel" => Mode::Adaptavel,
            _ => return Err("Escolha normal, barulho ou adaptavel.".into()),
        }),
    };
    let path = match args.config {
        Some(path) => path,
        None => settings::path()?,
    };
    let mut settings = settings::load(&path)?;
    if let Some(ble) = args.ble_address {
        settings.ble_address = ble;
    }
    if let Some(audio) = args.audio_address {
        settings.audio_address = audio;
    }
    let (mut session, current) = bluetooth::Session::open(&settings).await?;
    let actual = match mode {
        Some(mode) => session.apply(mode).await,
        None => Ok(current),
    };
    session.close().await;
    let actual = actual?;
    if let Some(mode) = mode {
        settings.preferred_mode = mode;
        settings::save(&path, &settings)?;
    }
    Ok(actual)
}
