//! What the program's crate of a project gives to the server.

#[cfg(test)]
mod app {
    use mcpref_server::{App, Problem, StartError};

    /// Starts an app with these values, as far as its own check.
    fn start(namespace: &'static str, name: &'static str, description: &'static str) -> StartError {
        let app = App::new(namespace, name, description, "1.0.0");
        // No transport is named, so an app whose values are right stops there, before it serves.
        let matches = app.command().try_get_matches_from(["x"]);
        app.run(&matches.unwrap_or_default()).unwrap_err()
    }

    fn refused(namespace: &'static str, name: &'static str, description: &'static str) -> String {
        let error = start(namespace, name, description);
        let problem = Problem::from(&error);
        assert!(problem.kind.ends_with("#identity-invalid"), "{error}");
        assert_eq!(problem.exit_code, 70);
        error.to_string()
    }

    #[test]
    fn a_namespace_that_is_no_domain_is_refused() {
        let text = refused("not a domain", "weather", "Forecasts");
        assert!(text.contains("namespace 'not a domain'"), "{text}");
        let text = refused("com", "weather", "Forecasts");
        assert!(text.contains("namespace 'com'"), "{text}");
    }

    #[test]
    fn a_name_that_no_crate_could_have_is_refused() {
        let text = refused("com.example", "Weather_Server", "Forecasts");
        assert!(text.contains("name 'Weather_Server'"), "{text}");
    }

    #[test]
    fn a_description_that_is_empty_long_or_hidden_is_refused() {
        assert!(refused("com.example", "weather", "").contains("description"));
        let long: &'static str = "x".repeat(101).leak();
        assert!(refused("com.example", "weather", long).contains("1 to 100"));
        let hidden = refused("com.example", "weather", "left \u{202E} right");
        assert!(hidden.contains("invisible"), "{hidden}");
    }

    #[test]
    fn values_that_generation_accepts_reach_the_start() {
        let error = start(
            "org.example.tools-team",
            "trail-notes",
            "It's \"quick\" é 🦀",
        );
        assert!(!matches!(error, StartError::Identity { .. }), "{error}");
    }

    #[test]
    fn a_variable_carries_the_name_of_the_project() {
        let app = App::new("com.example", "trail-notes", "Notes", "1.0.0");
        assert_eq!(app.variable("MOUNTS_FILE"), "TRAIL_NOTES_MOUNTS_FILE");
    }
}
