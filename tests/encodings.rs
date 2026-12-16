use rosu_map::Beatmap;

#[test]
fn utf8_no_bom() {
    let bytes = b"osu file format v42\n\n";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);

    let bytes = b"\x20\x09\n\nosu file format v42\n\n";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);
}

#[test]
fn utf8_bom() {
    let bytes = b"\xEF\xBB\xBFosu file format v42\n\n";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);

    let bytes = b"\xEF\xBB\xBF\x20\x09\n\nosu file format v42\n\n";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);
}

#[test]
fn utf16_le() {
    let bytes = b"\xFF\xFEo\0s\0u\0 \0f\0i\0l\0e\0 \0f\0o\0r\0m\0a\0t\0 \0v\04\02\0\n\0\n\0";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);

    let bytes = b"\xFF\xFE\x09\x20\n\0\n\0o\0s\0u\0 \0f\0i\0l\0e\0 \0f\0o\0r\0m\0a\0t\0 \0v\04\02\0\n\0\n\0";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);
}

#[test]
fn utf16_be() {
    let bytes = b"\xFE\xFF\0o\0s\0u\0 \0f\0i\0l\0e\0 \0f\0o\0r\0m\0a\0t\0 \0v\04\02\0\n\0\n";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);

    let bytes = b"\xFE\xFF\x20\x09\0\n\0\n\0o\0s\0u\0 \0f\0i\0l\0e\0 \0f\0o\0r\0m\0a\0t\0 \0v\04\02\0\n\0\n";
    let map = Beatmap::from_bytes(bytes).unwrap();
    assert_eq!(map.format_version, 42);
}

fn utf16_be_bytes(s: &str) -> Vec<u8> {
    let mut bytes = vec![0xFE, 0xFF];

    for unit in s.encode_utf16() {
        bytes.extend_from_slice(&unit.to_be_bytes());
    }

    bytes
}

fn utf16_le_bytes(s: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];

    for unit in s.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }

    bytes
}

#[test]
fn utf16_le_char_containing_newline_byte() {
    // U+0A28 is encoded as the UTF-16LE bytes [0x28, 0x0A] and U+200A as
    // [0x0A, 0x20]. The 0x0A bytes must not be treated as a line break.
    let map_str =
        "osu file format v14\n\n[Metadata]\nTitle: \u{0A28}\u{200A}test\nArtist: Someone\n";
    let bytes = utf16_le_bytes(map_str);
    let map = Beatmap::from_bytes(&bytes).unwrap();

    assert_eq!(map.title, "\u{0A28}\u{200A}test");
    assert_eq!(map.artist, "Someone");
}

#[test]
fn utf16_truncated_code_unit() {
    // A file truncated mid-code-unit must yield U+FFFD for the dangling
    // byte instead of dropping it silently.
    let mut bytes = utf16_le_bytes("osu file format v14\n\n[Metadata]\nTitle: ab");
    bytes.pop();

    let map = Beatmap::from_bytes(&bytes).unwrap();
    assert_eq!(map.title, "a\u{FFFD}");
}

#[test]
fn utf16_be_char_containing_newline_byte() {
    // U+0A28 is encoded as the UTF-16BE bytes [0x0A, 0x28] and U+200A as
    // [0x20, 0x0A]. The 0x0A bytes must not be treated as a line break.
    let map_str =
        "osu file format v14\n\n[Metadata]\nTitle: \u{0A28}\u{200A}test\nArtist: Someone\n";
    let bytes = utf16_be_bytes(map_str);
    let map = Beatmap::from_bytes(&bytes).unwrap();

    assert_eq!(map.title, "\u{0A28}\u{200A}test");
    assert_eq!(map.artist, "Someone");
}
