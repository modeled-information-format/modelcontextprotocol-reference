//! Each problem that stops the program has a section on the errors page, and each section a problem.

#[cfg(test)]
mod errors {
    use std::collections::BTreeSet;
    use std::io;

    use mcpref_core::{BuildError, IdentityError, LogError};
    use mcpref_server::{Problem, StartError};
    use mcpref_stdio::StdioError;
    use mcpref_tools::RegistryError;

    const PAGE: &str = include_str!("../../../docs/reference/errors.md");

    fn every_problem() -> Vec<Problem> {
        let source = || io::Error::other("no");
        let identity = mcpref_core::Identity::new("", "", "", "").unwrap_err();
        let errors: [StartError; 8] = [
            StartError::File {
                path: "x".into(),
                source: source(),
            },
            StartError::NoAuditFile,
            StdioError::Connection.into(),
            IdentityError::into(identity),
            RegistryError::NameTwice { name: "x" }.into(),
            build_error().into(),
            log_error().into(),
            StartError::Runtime { source: source() },
        ];
        errors.iter().map(Problem::from).collect()
    }

    fn build_error() -> BuildError {
        use mcpref_core::{Identity, ServerBuilder};
        use mcpref_tools::{Limits, Registry};
        let tools = || std::sync::Arc::new(Registry::new().offer(Limits::default(), None).unwrap());
        let identity = Identity::new("com.example", "test", "1", "A test").unwrap();
        let twice = ServerBuilder::new(identity).tools(tools()).tools(tools());
        twice.build().err().unwrap()
    }

    fn log_error() -> LogError {
        let start = || {
            let level = tracing::level_filters::LevelFilter::OFF;
            mcpref_core::log::start(level, io::sink(), jiff::Timestamp::now)
        };
        let _ = start();
        start().unwrap_err()
    }

    #[test]
    fn the_page_and_the_program_name_the_same_problems() {
        let problems = every_problem();
        let known: BTreeSet<&str> = problems
            .iter()
            .filter_map(|problem| problem.kind.split_once('#'))
            .map(|x| x.1)
            .collect();
        let shown: BTreeSet<&str> = PAGE
            .lines()
            .filter_map(|line| line.strip_prefix("## "))
            .collect();
        assert_eq!(known, shown);
        for problem in problems {
            assert!(PAGE.contains(problem.title), "{}", problem.title);
            assert!(
                PAGE.contains(problem.suggested_fix.description),
                "{}",
                problem.kind
            );
            let codes = format!("| {} | {} |", problem.status, problem.exit_code);
            assert!(PAGE.contains(&codes), "{}: {codes}", problem.kind);
            let text = problem.to_string();
            assert!(
                text.starts_with("Error: ") && text.contains("\n  Fix: "),
                "{text}"
            );
        }
    }
}
