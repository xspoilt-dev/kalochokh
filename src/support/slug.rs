pub fn make_slug(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let mut last_dash = true;

    for ch in input.trim().chars() {
        if ch.is_alphanumeric() || is_bengali_mark(ch) {
            for lower in ch.to_lowercase() {
                slug.push(lower);
            }
            last_dash = false;
        } else if !last_dash && (ch.is_whitespace() || ch == '-' || ch == '_' || ch == '/') {
            slug.push('-');
            last_dash = true;
        }
    }

    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        format!("news-{}", laravel::now().timestamp().as_second())
    } else {
        trimmed
    }
}

fn is_bengali_mark(ch: char) -> bool {
    matches!(ch as u32, 0x0980..=0x09FF)
}

pub fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut inside = false;
    for ch in input.chars() {
        match ch {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::{make_slug, strip_html_tags};

    #[test]
    fn generates_bangla_and_latin_slugs() {
        assert_eq!(make_slug("ঢাকায় নতুন মেট্রোরেল!"), "ঢাকায়-নতুন-মেট্রোরেল");
        assert_eq!(make_slug("Digital Bangla 2026"), "digital-bangla-2026");
    }

    #[test]
    fn strips_html_cleanly() {
        assert_eq!(strip_html_tags("<p>Hello <b>World</b></p>"), "Hello World");
    }
}
