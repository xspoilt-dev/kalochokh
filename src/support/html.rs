pub fn sanitize_article_html(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let mut out = trimmed.to_string();
    for tag in ["script", "style", "iframe", "object", "embed", "form"] {
        out = strip_tag_block(&out, tag);
    }

    out = strip_inline_handlers(&out);
    out = out
        .replace("javascript:", "#")
        .replace("JAVASCRIPT:", "#")
        .replace("vbscript:", "#");

    out
}

fn strip_tag_block(input: &str, tag: &str) -> String {
    let lower = input.to_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut result = String::with_capacity(input.len());
    let mut cursor = 0;

    while let Some(rel_start) = lower[cursor..].find(&open) {
        let start = cursor + rel_start;
        result.push_str(&input[cursor..start]);

        if let Some(rel_end) = lower[start..].find(&close) {
            cursor = start + rel_end + close.len();
        } else if let Some(gt) = lower[start..].find('>') {
            cursor = start + gt + 1;
        } else {
            cursor = input.len();
            break;
        }
    }
    result.push_str(&input[cursor..]);
    result
}

fn strip_inline_handlers(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();

    while let Some((idx, ch)) = chars.next() {
        if ch == '<' {
            let rest = &input[idx..];
            if let Some(gt_offset) = rest.find('>') {
                let tag_content = &rest[..=gt_offset];
                let cleaned_tag = clean_tag_attributes(tag_content);
                result.push_str(&cleaned_tag);
                for _ in 0..gt_offset {
                    chars.next();
                }
                continue;
            }
        }
        result.push(ch);
    }

    result
}

fn clean_tag_attributes(tag: &str) -> String {
    let lower = tag.to_lowercase();
    if !lower.contains(" on") {
        return tag.to_string();
    }

    let mut out = String::with_capacity(tag.len());
    let mut i = 0;
    let bytes = tag.as_bytes();

    while i < bytes.len() {
        if i + 3 < bytes.len()
            && bytes[i].is_ascii_whitespace()
            && bytes[i + 1].eq_ignore_ascii_case(&b'o')
            && bytes[i + 2].eq_ignore_ascii_case(&b'n')
            && bytes[i + 3].is_ascii_alphabetic()
        {
            i += 1;
            while i < bytes.len() && bytes[i] != b'=' && bytes[i] != b'>' && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'=' {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                    let quote = bytes[i];
                    i += 1;
                    while i < bytes.len() && bytes[i] != quote {
                        i += 1;
                    }
                    if i < bytes.len() {
                        i += 1;
                    }
                } else {
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                        i += 1;
                    }
                }
            }
            continue;
        }

        if let Some(ch) = tag[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::sanitize_article_html;

    #[test]
    fn removes_scripts_and_inline_handlers() {
        let dirty = r#"<p onclick="alert(1)">বাংলা সংবাদ</p><script>steal()</script>"#;
        let clean = sanitize_article_html(dirty);
        assert!(!clean.contains("<script"));
        assert!(!clean.contains("onclick"));
        assert!(clean.contains("বাংলা সংবাদ"));
    }
}
