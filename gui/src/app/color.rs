use iced::Color;

pub(super) const PALETTE: [(u8, u8, u8); 19] = [
    (52, 111, 211),
    (255, 0, 0),
    (118, 185, 0),
    (255, 193, 7),
    (255, 255, 255),
    (0, 255, 200),
    (0, 255, 127),
    (0, 255, 0),
    (127, 255, 0),
    (170, 255, 0),
    (255, 255, 0),
    (255, 127, 90),
    (255, 127, 0),
    (255, 0, 127),
    (255, 0, 200),
    (127, 0, 200),
    (0, 0, 200),
    (0, 127, 200),
    (63, 127, 127),
];

pub(super) fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
pub(super) fn format_hex_color(color: Color) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        to_u8(color.r),
        to_u8(color.g),
        to_u8(color.b)
    )
}
pub(super) fn parse_hex_color(value: &str) -> Option<(u8, u8, u8)> {
    let digits = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some((
        u8::from_str_radix(&digits[0..2], 16).ok()?,
        u8::from_str_radix(&digits[2..4], 16).ok()?,
        u8::from_str_radix(&digits[4..6], 16).ok()?,
    ))
}
