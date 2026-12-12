//! Class-string composition and Tailwind class verification helpers.

/// Joins non-empty Tailwind class slices with single spaces.
pub fn cn<const N: usize>(parts: [&str; N]) -> String {
    let mut out = String::new();
    for part in parts {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(trimmed);
    }
    out
}

/// Validates every Tailwind class token against NSH's built-in theme and `nsh-base` tokens.
#[cfg(test)]
pub fn unknown_classes(classes: &str) -> Vec<String> {
    let mut theme = nsh_core::tailwind::Theme::default();
    if let Ok(tokens) = nsh_base::tokens_of(None) {
        theme.set_tokens(&tokens);
    }
    nsh_core::tailwind::parse(&theme, classes)
        .unknown()
        .iter()
        .map(|s| s.as_ref().to_owned())
        .collect()
}
