//! What the compiler checks about a page.

use crate::page::Settings;

/// Stops the build if a client would refuse the page, or if a setting would allow more than it says.
pub const fn check(uri: &str, html: &str, settings: &Settings) {
    assert!(
        is_uri(uri.as_bytes()),
        "the URI of a page starts with ui:// and goes on with letters, digits, and - _ . /"
    );
    assert!(
        starts_with(html.as_bytes(), b"<!doctype html>"),
        "a page starts with <!doctype html>"
    );
    origins(settings.connect);
    origins(settings.load);
    origins(settings.frames);
    origins(settings.bases);
}

const fn is_uri(uri: &[u8]) -> bool {
    let mut at = 5;
    while at < uri.len() {
        if !(uri[at].is_ascii_alphanumeric() || matches!(uri[at], b'-' | b'_' | b'.' | b'/')) {
            return false;
        }
        at += 1;
    }
    uri.len() > 5 && starts_with(uri, b"ui://") && uri[5] != b'/'
}

const fn origins(list: &[&str]) {
    let mut at = 0;
    while at < list.len() {
        assert!(
            is_origin(list[at].as_bytes()),
            "an origin is like https://example.com, https://*.example.com, or wss://example.com:8443"
        );
        at += 1;
    }
}

/// Clients put origins in a header, where a space or a semicolon would start another rule.
const fn is_origin(origin: &[u8]) -> bool {
    let start = if starts_with(origin, b"https://") {
        8
    } else if starts_with(origin, b"wss://") {
        6
    } else {
        return false;
    };
    let mut at = start;
    // Every subdomain, but never every site.
    if origin.len() > start + 2 && origin[start] == b'*' && origin[start + 1] == b'.' {
        at += 2;
    }
    if at == origin.len() || !origin[at].is_ascii_alphanumeric() {
        return false;
    }
    while at < origin.len() {
        if !(origin[at].is_ascii_alphanumeric() || matches!(origin[at], b'-' | b'.' | b':')) {
            return false;
        }
        at += 1;
    }
    true
}

/// Whether the text starts with these lower-case letters, in upper or lower case.
const fn starts_with(text: &[u8], start: &[u8]) -> bool {
    let mut at = 0;
    while at < start.len() {
        if at == text.len() || text[at].to_ascii_lowercase() != start[at] {
            return false;
        }
        at += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_origin_is_one_place_and_cannot_add_a_rule() {
        for good in [
            "https://example.com",
            "https://*.example.com",
            "wss://example.com:8443",
        ] {
            assert!(is_origin(good.as_bytes()), "{good}");
        }
        for bad in [
            "",
            "*",
            "https://",
            "https://*",
            "https://*.",
            "https:",
            "http://example.com",
            "data:",
            "https://example.com; script-src *",
            "https://example.com https://other.example",
            "https://example.com;sandbox",
            "https://example.com other",
            "https://example.com/path",
            "https://a.*.example.com",
            "'unsafe-eval'",
        ] {
            assert!(!is_origin(bad.as_bytes()), "{bad}");
        }
    }

    #[test]
    fn a_page_has_a_uri_of_its_own_kind() {
        assert!(is_uri(b"ui://weather/forecast"));
        for bad in [
            "ui://",
            "ui:///x",
            "https://example.com",
            "ui://a b",
            "ui://a?b",
        ] {
            assert!(!is_uri(bad.as_bytes()), "{bad}");
        }
    }
}
