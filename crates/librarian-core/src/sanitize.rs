//! Windows-safe file name handling.

/// Conservative MAX_PATH budget (260 including the terminating NUL).
pub const MAX_PATH: usize = 259;
const MAX_COMPONENT: usize = 255;

const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Sanitize a single path component (file or directory name).
pub fn component(raw: &str) -> String {
    let mut s: String = raw
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if (c as u32) < 32 => '_',
            c => c,
        })
        .collect();
    // Trailing dots and spaces are silently dropped by Win32; remove them.
    while s.ends_with('.') || s.ends_with(' ') {
        s.pop();
    }
    let s = s.trim_start().to_string();
    let mut s = if s.is_empty() || s.chars().all(|c| c == '.') { "_".to_string() } else { s };
    let base = s.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    if RESERVED.contains(&base.as_str()) {
        s.insert(0, '_');
    }
    truncate_utf16(&s, MAX_COMPONENT)
}

pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Truncate to at most `max` UTF-16 units without splitting a char.
pub fn truncate_utf16(s: &str, max: usize) -> String {
    let mut n = 0;
    let mut out = String::new();
    for c in s.chars() {
        n += c.len_utf16();
        if n > max {
            break;
        }
        out.push(c);
    }
    out
}

/// Split `file` into (stem, ext) where ext excludes the dot. Leading-dot
/// names like `.bashrc` have no extension.
pub fn split_name(file: &str) -> (&str, &str) {
    match file.rfind('.') {
        Some(i) if i > 0 => (&file[..i], &file[i + 1..]),
        _ => (file, ""),
    }
}

pub fn join_name(stem: &str, ext: &str) -> String {
    if ext.is_empty() { stem.to_string() } else { format!("{stem}.{ext}") }
}

/// Shorten the stem so `dir/stem.ext` stays within MAX_PATH. Returns None
/// if even a 1-char stem cannot fit.
pub fn fit_name(dir_len_utf16: usize, stem: &str, ext: &str, suffix: &str) -> Option<String> {
    let ext_part = if ext.is_empty() { 0 } else { utf16_len(ext) + 1 };
    // +1 for the separator.
    let budget = MAX_PATH.checked_sub(dir_len_utf16 + 1 + ext_part + utf16_len(suffix))?;
    let budget = budget.min(MAX_COMPONENT.saturating_sub(ext_part + utf16_len(suffix)));
    if budget == 0 {
        return None;
    }
    let stem = truncate_utf16(stem, budget);
    let stem = stem.trim_end_matches(['.', ' ']);
    let stem = if stem.is_empty() { "_" } else { stem };
    Some(join_name(&format!("{stem}{suffix}"), ext))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_illegal_and_trailing() {
        assert_eq!(component("a<b>c:d\"e|f?g*h. . "), "a_b_c_d_e_f_g_h");
        assert_eq!(component("..."), "_");
        assert_eq!(component(""), "_");
    }

    #[test]
    fn reserved_names() {
        assert_eq!(component("CON"), "_CON");
        assert_eq!(component("nul.txt"), "_nul.txt");
        assert_eq!(component("com1 .log"), "_com1 .log");
        assert_eq!(component("CONSOLE.txt"), "CONSOLE.txt");
    }

    #[test]
    fn fit_respects_max_path() {
        let long = "x".repeat(400);
        let name = fit_name(100, &long, "pdf", " (2)").unwrap();
        assert!(100 + 1 + utf16_len(&name) <= MAX_PATH);
        assert!(name.ends_with(" (2).pdf"));
    }

    #[test]
    fn unicode_truncation_is_char_safe() {
        let s = "😀".repeat(200); // 2 UTF-16 units each
        let t = truncate_utf16(&s, 255);
        assert_eq!(utf16_len(&t), 254);
    }

    #[test]
    fn split() {
        assert_eq!(split_name("a.tar.gz"), ("a.tar", "gz"));
        assert_eq!(split_name(".env"), (".env", ""));
        assert_eq!(split_name("noext"), ("noext", ""));
    }
}
