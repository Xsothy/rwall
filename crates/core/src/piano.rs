//! Piano bits the config needs (the keyboard itself lives in the desktop app).

pub fn parse_note(s: &str) -> Option<u8> {
    let mut chars = s.chars();
    let semi = match chars.next()?.to_ascii_uppercase() {
        'C' => 0, 'D' => 2, 'E' => 4, 'F' => 5, 'G' => 7, 'A' => 9, 'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (acc, rest) = match rest.chars().next() {
        Some('#') => (1, &rest[1..]),
        Some('b') => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let oct: i32 = if rest.is_empty() { 4 } else { rest.parse().ok()? };
    let n = 12 * (oct + 1) + semi + acc;
    (21..=108).contains(&n).then_some(n as u8)
}
