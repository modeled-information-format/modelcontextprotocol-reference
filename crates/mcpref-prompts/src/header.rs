//! The header of a prompt, between two lines of `---`.

use serde::Deserialize;

/// What the header says.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    /// Has to be the name of the file, if it is there.
    pub name: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub arguments: Vec<Argument>,
}

/// An argument of the prompt.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Argument {
    pub name: String,
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
    /// Values to offer while a person types. Any other value is accepted too.
    #[serde(default)]
    pub suggestions: Vec<String>,
}

/// Takes a file apart into its header and its text.
pub fn split(file: &str) -> Result<(Header, &str), String> {
    const NONE: &str = "it has to start with a header between two lines of '---'";
    let file = file.strip_prefix('\u{feff}').unwrap_or(file);
    let mut lines = file.split_inclusive('\n');
    let mut at = lines
        .next()
        .filter(|line| line.trim_end() == "---")
        .ok_or(NONE)?
        .len();
    let start = at;
    for line in lines {
        if line.trim_end() == "---" {
            let header = read(&file[start..at])?;
            return Ok((header, file[at + line.len()..].trim()));
        }
        at += line.len();
    }
    Err(NONE.to_owned())
}

fn read(yaml: &str) -> Result<Header, String> {
    if yaml.trim().is_empty() {
        return Ok(Header::default());
    }
    // The empty line stands for the first `---`, so that a message gives the line in the file.
    yaml_serde::from_str(&format!("\n{yaml}")).map_err(|error| format!("in its header: {error}"))
}
