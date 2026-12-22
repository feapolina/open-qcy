use open_qcy::protocol::{parse_eq_layout, EqLayout};

fn modern_layout() -> EqLayout {
    let mut reply = [0; 75];
    reply[..3].copy_from_slice(&[0x22, 0x49, 1]);
    parse_eq_layout(&reply).unwrap().1
}

#[test]
fn bass_preset_encodes_ten_peaking_filters() {
    let payload = modern_layout().preset_command(3).unwrap();
    assert_eq!(payload.len(), 75);
    assert_eq!(&payload[..12], &[0x22, 0x49, 3, 0x0c, 0xfe, 55, 0, 0x58, 2, 40, 0, 2]);
    assert!(payload[5..].chunks_exact(7).all(|band| band[6] == 2));
}

#[test]
fn shorter_legacy_reply_selects_matching_write_format() {
    let reply = [0x20, 15, 1, 0xda, 0xfd, 55, 0, 250, 0, 40, 0, 220, 0, 0xb4, 0xfb, 80, 0];
    let (preset, layout) = parse_eq_layout(&reply).unwrap();
    assert_eq!(preset, 1);
    let command = layout.preset_command(3).unwrap();
    assert_eq!(command, [0x20, 15, 3, 0x0c, 0xfe, 55, 0, 0x58, 2, 40, 0, 220, 0, 0x7c, 0xfc, 120, 0]);
}

#[test]
fn modern_reply_accepts_a_smaller_number_of_whole_bands() {
    let reply = [0x22, 10, 4, 0xda, 0xfd, 55, 0, 38, 2, 40, 0, 2];
    assert_eq!(parse_eq_layout(&reply).map(|result| result.0), Some(4));
    assert!(parse_eq_layout(&reply[..11]).is_none());
}

#[test]
fn eq_reply_requires_a_complete_preset() {
    let layout = modern_layout();
    let payload = layout.preset_command(1).unwrap();
    assert_eq!(parse_eq_layout(&payload).map(|result| result.0), Some(1));
    assert!(parse_eq_layout(&payload[..74]).is_none());
    assert!(layout.preset_command(0).is_none());
    assert!(layout.preset_command(6).is_none());
}
