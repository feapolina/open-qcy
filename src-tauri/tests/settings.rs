use open_qcy::{
    protocol::Mode,
    settings::{load, save},
};

#[test]
fn reads_legacy_preferences_and_persists_confirmed_mode() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(&path, r#"{"ble_address":"00:11:22:33:44:55","audio_address":"00:11:22:33:44:66","restore":true,"preferred_mode":"normal"}"#).unwrap();
    let mut settings = load(&path).unwrap();
    assert!(settings.restore);
    assert_eq!(settings.preferred_mode, Mode::Normal);
    settings.preferred_mode = Mode::Barulho;
    save(&path, &settings).unwrap();
    assert_eq!(load(&path).unwrap().preferred_mode, Mode::Barulho);
    std::fs::write(&path, "broken").unwrap();
    assert!(save(&path, &settings).is_err());
    assert_eq!(std::fs::read_to_string(path).unwrap(), "broken");
}
