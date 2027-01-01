//! What a client may mount while the server runs. Every source here is invented.

#[cfg(test)]
mod runtime {
    use mcpref_content_oci::{OciError, Sources};

    const DIGEST: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

    fn sources(written: &[&str]) -> Result<Sources, OciError> {
        let written: Vec<String> = written.iter().map(|text| (*text).to_owned()).collect();
        Sources::new(&written)
    }

    #[test]
    fn a_list_without_a_source_is_refused() {
        assert_eq!(sources(&[]), Err(OciError::NoRuntimeSource));
    }

    #[test]
    fn a_source_that_would_allow_everything_is_refused() {
        for text in ["", " ", "/", "//", "\\"] {
            let found = sources(&["/srv/packs", text]);
            assert!(
                matches!(found, Err(OciError::BadRuntimeSource { .. })),
                "{text:?}: {found:?}"
            );
        }
        let found = sources(&["/srv/packs/../.."]);
        assert!(
            matches!(found, Err(OciError::BadRuntimeSource { .. })),
            "{found:?}"
        );
    }

    #[test]
    fn a_source_under_an_allowed_one_is_allowed() {
        let allowed = sources(&["/srv/packs/", "registry.example/team"]).unwrap();
        for source in [
            format!("/srv/packs@{DIGEST}"),
            format!("/srv/packs/review@{DIGEST}"),
            format!("/srv/packs/deep/review@{DIGEST}"),
            format!("registry.example/team/review@{DIGEST}"),
        ] {
            assert_eq!(allowed.allow(&source), Ok(()), "{source}");
        }
    }

    #[test]
    fn a_source_off_the_list_is_refused() {
        let allowed = sources(&["/srv/packs"]).unwrap();
        for source in [
            // Another folder whose name only starts as the allowed one does.
            format!("/srv/packs-other/review@{DIGEST}"),
            format!("/srv@{DIGEST}"),
            format!("/etc@{DIGEST}"),
            // A path that starts in the allowed folder and leaves it.
            format!("/srv/packs/../secret@{DIGEST}"),
            format!("/srv/packs/a/../../secret@{DIGEST}"),
            format!("/srv/packs\\..\\secret@{DIGEST}"),
            format!("srv/packs/review@{DIGEST}"),
            "/srv/packs-other".to_owned(),
            String::new(),
        ] {
            let found = allowed.allow(&source);
            assert!(
                matches!(found, Err(OciError::SourceNotAllowed { .. })),
                "{source}: {found:?}"
            );
        }
    }

    #[test]
    fn a_refusal_of_a_source_is_short_and_shows_no_control_character() {
        let allowed = sources(&["/srv/packs"]).unwrap();
        let source = format!("/elsewhere/{}@{DIGEST}", "k\u{1b}".repeat(200));
        let fault = allowed.allow(&source).unwrap_err().to_string();
        assert!(!fault.contains('\u{1b}'), "{fault}");
        assert!(fault.len() < 300, "{fault}");
    }
}
