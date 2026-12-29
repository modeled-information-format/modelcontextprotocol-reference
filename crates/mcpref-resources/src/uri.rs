//! The URIs of files.

use std::fmt::Write;

/// The start of every URI. The rest is the path in the folder.
const START: &str = "content:///";

/// The URI of a file.
pub fn of(path: &str) -> String {
    format!("{START}{}", encode(path))
}

/// Writes every byte that has a meaning in a URI as `%` and two digits, except for `/`.
pub fn encode(path: &str) -> String {
    path.bytes().fold(String::new(), |mut uri, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            // Writing to a `String` cannot fail.
            let _ = write!(uri, "%{byte:02X}");
        }
        uri
    })
}
