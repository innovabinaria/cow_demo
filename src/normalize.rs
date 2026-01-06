use std::borrow::Cow;

/// Optimized + correct for both `Borrowed` and `Owned`.
pub fn normalize_username_with_cow<'a>(name: Cow<'a, str>) -> Cow<'a, str> {
    // Compute “needs changes” without consuming `name`
    let (needs_trim, needs_lower) = {
        let s = name.as_ref();
        let needs_trim = s.starts_with(char::is_whitespace) || s.ends_with(char::is_whitespace);
        let needs_lower = s.bytes().any(|b| (b'A'..=b'Z').contains(&b));
        (needs_trim, needs_lower)
    };

    if !(needs_trim || needs_lower) {
        return name; // valid here (`Borrowed` or `Owned`)
    }

    match name {
        Cow::Borrowed(s) => {
            let trimmed = if needs_trim { s.trim() } else { s };
            if needs_lower {
                // 1 allocation (required)
                Cow::Owned(trimmed.to_ascii_lowercase())
            } else {
                // 0 allocations (safe because it comes from the caller)
                Cow::Borrowed(trimmed)
            }
        }
        Cow::Owned(mut s) => {
            // 0 extra allocations: trim in-place
            if needs_trim {
                trim_in_place(&mut s);
            }
            // 0 extra allocations: lowercase in-place
            if needs_lower {
                s.make_ascii_lowercase();
            }
            Cow::Owned(s)
        }
    }
}

/// Without Cow: always allocates (creates a new `String`).
pub fn normalize_username_no_cow(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

/// Trims leading/trailing whitespace **in-place** (without allocating).
fn trim_in_place(s: &mut String) {
    let _bytes = s.as_bytes();

    // Find the first non-whitespace character.
    // (Using `char_indices` is Unicode-aware; this keeps the trim correct for typical whitespace.)
    // If you want full control/variants, we can adjust this implementation.
    let start = s
        .char_indices()
        .find(|&(_, ch)| !ch.is_whitespace())
        .map(|(i, _)| i)
        .unwrap_or(s.len());

    let end = s
        .char_indices()
        .rev()
        .find(|&(_, ch)| !ch.is_whitespace())
        .map(|(i, ch)| i + ch.len_utf8())
        .unwrap_or(0);

    if start == 0 && end == s.len() {
        return; // already trimmed
    }

    if start >= end {
        s.clear();
        return;
    }

    // Trim the end first, then remove the prefix
    s.truncate(end);
    s.drain(..start);
}
