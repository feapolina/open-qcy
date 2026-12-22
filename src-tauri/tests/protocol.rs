use open_qcy::protocol::{decode, packet, parse_battery, parse_mode, Mode};

#[test]
fn query_has_the_legacy_wire_format() {
    assert_eq!(
        packet(42, &[0xfe, 1, 0x17]),
        [0xfe, 0xdc, 0xba, 0xc0, 0xff, 0, 4, 42, 0xfe, 1, 0x17, 0xef]
    );
}

#[test]
fn fragmented_reply_ignores_other_sequences() {
    let mut data = vec![0xfe, 0xdc];
    assert_eq!(decode(&mut data, 42).unwrap(), None);
    data.extend([0xba, 0x40, 0xff, 0, 2, 0, 41, 0xef]);
    data.extend([
        0xfe, 0xdc, 0xba, 0x40, 0xff, 0, 7, 0, 42, 0x17, 3, 1, 5, 0, 0xef,
    ]);
    assert_eq!(
        parse_mode(&decode(&mut data, 42).unwrap().unwrap()).unwrap(),
        Some(Mode::Adaptavel)
    );
}

#[test]
fn rejected_command_and_corrupt_frame_fail() {
    let mut reply = vec![0xfe, 0xdc, 0xba, 0x40, 0xff, 0, 2, 9, 42, 0xef];
    assert!(decode(&mut reply, 42).is_err());
    let mut reply = vec![0xfe, 0xdc, 0xba, 0x40, 0xff, 0, 2, 0, 42, 0];
    assert!(decode(&mut reply, 42).is_err());
}

#[test]
fn battery_reply_uses_the_headset_percentage_without_the_charging_bit() {
    assert_eq!(parse_battery(&[4, 0, 0xb2, 0, 0]), Some(50));
}

#[test]
fn battery_request_and_reply_use_the_adv_opcode() {
    use open_qcy::protocol::{decode_response, encode_request};

    assert_eq!(
        encode_request(0xc1, 42, &[0, 0, 0x0d, 0x21]),
        [0xfe, 0xdc, 0xba, 0xc0, 0xc1, 0, 5, 42, 0, 0, 0x0d, 0x21, 0xef]
    );
    let mut reply = vec![0xfe, 0xdc, 0xba, 0, 0xff, 0, 2, 0, 42, 0xef];
    reply.extend([0xfe, 0xdc, 0xba, 0, 0xc1, 0, 7, 0, 42, 4, 0, 94, 0, 0, 0xef]);
    assert_eq!(decode_response(&mut reply, 0xc1, 42).unwrap(), Some(vec![4, 0, 94, 0, 0]));
}

#[test]
fn battery_reply_skips_other_attributes() {
    assert_eq!(parse_battery(&[2, 5, 1, 4, 0, 94, 0, 0]), Some(94));
}

#[test]
fn unavailable_or_invalid_battery_replies_have_no_percentage() {
    assert_eq!(parse_battery(&[2, 5, 1]), None);
    assert_eq!(parse_battery(&[4, 0, 50]), None);
    assert_eq!(parse_battery(&[2, 0, 101]), None);
}

#[test]
fn game_mode_uses_the_work_mode_attribute() {
    use open_qcy::protocol::{game_mode_command, parse_game_mode};

    assert_eq!(game_mode_command(true), [2, 5, 2]);
    assert_eq!(game_mode_command(false), [2, 5, 1]);
    assert_eq!(parse_game_mode(&[4, 0, 90, 0, 0, 2, 5, 2]), Some(true));
    assert_eq!(parse_game_mode(&[2, 5, 1]), Some(false));
    assert_eq!(parse_game_mode(&[2, 5, 0]), None);
    assert_eq!(parse_game_mode(&[2, 5]), None);
}

#[test]
fn custom_game_mode_reply_uses_its_own_on_and_off_values() {
    use open_qcy::protocol::parse_custom_game_mode;

    assert_eq!(parse_custom_game_mode(&[9, 1, 1]), Some(true));
    assert_eq!(parse_custom_game_mode(&[9, 1, 2]), Some(false));
    assert_eq!(parse_custom_game_mode(&[9, 1, 0]), None);
}

#[test]
fn transparency_uses_the_h3_ambient_sound_command() {
    assert_eq!(Mode::Transparencia.bytes(), [3, 1, 4]);
    assert_eq!(parse_mode(&[0x17, 3, 3, 1, 4]).unwrap(), Some(Mode::Transparencia));
    assert_eq!(Mode::Transparencia.next(), Mode::Normal);
}

#[test]
fn low_battery_alert_rearms_only_after_recovery() {
    use open_qcy::protocol::LowBatteryAlert;
    let mut alert = LowBatteryAlert::default();
    assert!(!alert.update(false, Some(19)));
    assert!(alert.update(true, Some(20)));
    assert!(!alert.update(true, Some(19)));
    assert!(!alert.update(true, None));
    assert!(!alert.update(true, Some(19)));
    assert!(!alert.update(true, Some(21)));
    assert!(alert.update(true, Some(20)));
}
