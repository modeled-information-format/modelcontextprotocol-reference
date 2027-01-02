//! Only the push of a version tag publishes. A run started by hand is a rehearsal
//! on a branch and on a tag: it signs nothing and publishes no crate or release.
//! While the repository is private, neither workflow runs any job (ADR-005).
//!
//! No workflow is started. The test reads the conditions of `release.yml` and
//! `publish.yml` and evaluates them as GitHub Actions does for each event.

#[cfg(test)]
mod release_workflows {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    use yaml_serde::Value;

    /// What an expression evaluates to: GitHub distinguishes `false` from `'false'`.
    #[derive(Clone, Debug, PartialEq)]
    enum Term {
        Flag(bool),
        Text(String),
    }

    impl Term {
        const fn holds(&self) -> bool {
            match self {
                Self::Flag(flag) => *flag,
                Self::Text(text) => !text.is_empty(),
            }
        }

        fn text(&self) -> String {
            match self {
                Self::Flag(flag) => flag.to_string(),
                Self::Text(text) => text.clone(),
            }
        }

        fn or(self, other: Self) -> Self {
            if self.holds() { self } else { other }
        }

        fn and(self, other: Self) -> Self {
            if self.holds() { other } else { self }
        }
    }

    type Context = BTreeMap<&'static str, Term>;

    /// Splits a GitHub Actions expression into quoted strings, operators, and names.
    fn tokens(expression: &str) -> Vec<String> {
        let mut rest = expression.trim();
        let mut found = Vec::new();
        while !rest.is_empty() {
            let length = token_len(rest);
            assert!(length > 0, "cannot read {rest:?}");
            let (token, after) = rest.split_at(length);
            found.push(token.to_owned());
            rest = after.trim_start();
        }
        found.reverse();
        found
    }

    fn token_len(rest: &str) -> usize {
        if rest.starts_with('\'') {
            return rest.match_indices('\'').nth(1).unwrap().0 + 1;
        }
        if ["&&", "||", "==", "!="].iter().any(|o| rest.starts_with(o)) {
            return 2;
        }
        if rest.starts_with(['!', '(', ')', ',']) {
            return 1;
        }
        rest.find(|c: char| !(c.is_alphanumeric() || "._-".contains(c)))
            .unwrap_or(rest.len())
    }

    /// Evaluates a reversed token stream from the start.
    struct Reader<'a> {
        left: Vec<String>,
        context: &'a Context,
    }

    impl Reader<'_> {
        fn next_is(&mut self, token: &str) -> bool {
            let is = self.left.last().is_some_and(|next| next == token);
            if is {
                self.left.pop();
            }
            is
        }

        fn either(&mut self) -> Term {
            let mut value = self.both();
            while self.next_is("||") {
                value = value.or(self.both());
            }
            value
        }

        fn both(&mut self) -> Term {
            let mut value = self.compared();
            while self.next_is("&&") {
                value = value.and(self.compared());
            }
            value
        }

        fn compared(&mut self) -> Term {
            let value = self.single();
            if self.next_is("==") {
                Term::Flag(value == self.single())
            } else if self.next_is("!=") {
                Term::Flag(value != self.single())
            } else {
                value
            }
        }

        fn single(&mut self) -> Term {
            let token = self.left.pop().unwrap();
            if token == "!" {
                return Term::Flag(!self.single().holds());
            }
            if token == "(" {
                let value = self.either();
                assert!(self.next_is(")"));
                return value;
            }
            if let Some(text) = token.strip_prefix('\'') {
                return Term::Text(text.trim_end_matches('\'').to_owned());
            }
            if self.next_is("(") {
                return self.call(&token);
            }
            self.lookup(&token)
        }

        fn call(&mut self, name: &str) -> Term {
            assert_eq!(name, "startsWith", "a function this test does not know");
            let value = self.either().text();
            assert!(self.next_is(","));
            let prefix = self.either().text();
            assert!(self.next_is(")"));
            Term::Flag(value.starts_with(&prefix))
        }

        fn lookup(&self, name: &str) -> Term {
            match name {
                "true" | "false" => Term::Flag(name == "true"),
                n if n.starts_with("needs.") || n.starts_with("steps.") => {
                    Term::Text("true".to_owned())
                },
                n => self
                    .context
                    .get(n)
                    .cloned()
                    .unwrap_or_else(|| Term::Text(String::new())),
            }
        }
    }

    /// Evaluates a GitHub Actions expression, written with or without `${{ }}`.
    fn evaluate(expression: &str, context: &Context) -> Term {
        let trimmed = expression.trim();
        let inner = trimmed
            .strip_prefix("${{")
            .map_or(trimmed, |rest| rest.strip_suffix("}}").unwrap());
        let left = tokens(inner);
        let mut reader = Reader { left, context };
        let value = reader.either();
        assert!(
            reader.left.is_empty(),
            "cannot read the end of {expression:?}"
        );
        value
    }

    /// Whether the `if` of a job or step, when present, holds.
    fn passes(item: &Value, context: &Context) -> bool {
        match item.get("if") {
            None => true,
            Some(Value::Bool(flag)) => *flag,
            Some(condition) => evaluate(condition.as_str().unwrap(), context).holds(),
        }
    }

    fn workflow(name: &str) -> Value {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
        let content = std::fs::read_to_string(root.join(name)).unwrap();
        yaml_serde::from_str(&content).unwrap()
    }

    /// Whether a job runs: its own condition holds and every job it needs runs.
    fn job_runs(jobs: &Value, name: &str, context: &Context) -> bool {
        let job = jobs.get(name).unwrap();
        let needs = match job.get("needs") {
            None => Vec::new(),
            Some(Value::String(one)) => vec![one.as_str()],
            Some(several) => several
                .as_sequence()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .collect(),
        };
        passes(job, context) && needs.iter().all(|need| job_runs(jobs, need, context))
    }

    fn field<'a>(item: &'a Value, key: &str) -> &'a str {
        item.get(key).and_then(Value::as_str).unwrap_or("")
    }

    /// Whether a step signs, authenticates to publish, or publishes.
    fn step_publishes(step: &Value) -> bool {
        const ACTIONS: [&str; 2] = ["actions/attest", "crates-io-auth-action"];
        const COMMANDS: [&str; 4] = [
            "gh release create",
            "gh release edit",
            "gh release upload",
            "git push",
        ];
        let uses = field(step, "uses");
        let run = field(step, "run");
        let publishes_crates = run.contains("cargo publish") && !run.contains("--dry-run");
        publishes_crates
            || ACTIONS.iter().any(|action| uses.contains(action))
            || COMMANDS.iter().any(|cmd| run.contains(cmd))
    }

    fn step_label(step: &Value, index: usize) -> String {
        let name = field(step, "name");
        if name.is_empty() {
            let uses = field(step, "uses");
            if uses.is_empty() {
                format!("step-{index}")
            } else {
                uses.to_owned()
            }
        } else {
            name.to_owned()
        }
    }

    /// Every place in a workflow that can publish, and whether it runs in `context`.
    ///
    /// With `alone`, job dependencies are ignored so every publishing place must
    /// carry its own guard rather than relying on an earlier job being skipped.
    fn publishing(name: &str, context: &Context, alone: bool) -> BTreeMap<String, bool> {
        let wf = workflow(name);
        let jobs = wf.get("jobs").unwrap();
        let mut found = BTreeMap::new();
        for (job_key, job) in jobs.as_mapping().unwrap() {
            let job_name = job_key.as_str().unwrap();
            let runs = passes(job, context) && (alone || job_runs(jobs, job_name, context));
            let steps = job
                .get("steps")
                .and_then(Value::as_sequence)
                .into_iter()
                .flatten();
            let items = steps
                .enumerate()
                .filter(|(_, step)| step_publishes(step))
                .map(|(idx, step)| {
                    let place = format!("{job_name}/{idx}:{}", step_label(step, idx));
                    (place, runs && passes(step, context))
                });
            found.extend(items);
        }
        found
    }

    /// Builds the GitHub context for an event on `refs/<kind>/<name>`.
    fn run_context(event: &str, kind: &str, name: &str, private: bool) -> Context {
        let ref_type = if kind == "tags" { "tag" } else { "branch" };
        let mut ctx = Context::new();
        ctx.insert("github.event_name", Term::Text(event.to_owned()));
        ctx.insert("github.ref", Term::Text(format!("refs/{kind}/{name}")));
        ctx.insert("github.ref_name", Term::Text(name.to_owned()));
        ctx.insert("github.ref_type", Term::Text(ref_type.to_owned()));
        ctx.insert("github.event.repository.private", Term::Flag(private));
        ctx
    }

    const STARTED_BY_A_TAG: [&str; 2] = ["release.yml", "publish.yml"];

    #[test]
    fn a_pushed_tag_publishes_everything() {
        let expected = [("release.yml", 3), ("publish.yml", 3)];
        let ctx = run_context("push", "tags", "v1.2.3", false);
        for (name, least) in expected {
            let found = publishing(name, &ctx, false);
            assert!(found.len() >= least, "{name}: {found:?}");
            let skipped: Vec<_> = found.iter().filter(|(_, runs)| !**runs).collect();
            assert!(skipped.is_empty(), "{name}: {skipped:?}");
        }
    }

    #[test]
    fn a_run_by_hand_publishes_nothing_on_any_ref() {
        let mut wrong = BTreeSet::new();
        for (kind, name) in [("tags", "v1.2.3"), ("heads", "main")] {
            let ctx = run_context("workflow_dispatch", kind, name, false);
            for file in STARTED_BY_A_TAG {
                wrong.extend(
                    publishing(file, &ctx, true)
                        .into_iter()
                        .filter(|(_, runs)| *runs)
                        .map(|(place, _)| format!("{kind} {file} {place}")),
                );
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn every_condition_on_the_event_tells_a_pushed_tag_from_a_run_by_hand() {
        let tag = run_context("push", "tags", "v1.2.3", false);
        let by_hand = run_context("workflow_dispatch", "tags", "v1.2.3", false);
        for (file, least) in [("release.yml", 4), ("publish.yml", 8)] {
            let wf = workflow(file);
            let jobs = wf.get("jobs").unwrap().as_mapping().unwrap();
            let steps = jobs
                .values()
                .filter_map(|job| job.get("steps").and_then(Value::as_sequence))
                .flatten();
            let guarded: Vec<_> = jobs
                .values()
                .chain(steps)
                .filter(|item| {
                    let cond = field(item, "if");
                    cond.contains("github.event_name") || cond.contains("github.ref")
                })
                .collect();
            assert!(guarded.len() >= least, "{file}: {}", guarded.len());
            for item in guarded {
                let name = field(item, "name");
                assert!(passes(item, &tag), "{file}: {name} skips a pushed tag");
                assert!(!passes(item, &by_hand), "{file}: {name} runs by hand");
            }
        }
    }

    #[test]
    fn private_repository_skips_every_job() {
        let ctx = run_context("push", "tags", "v1.2.3", true);
        for file in STARTED_BY_A_TAG {
            let wf = workflow(file);
            let jobs = wf.get("jobs").unwrap();
            for (job_key, _) in jobs.as_mapping().unwrap() {
                let job_name = job_key.as_str().unwrap();
                assert!(
                    !job_runs(jobs, job_name, &ctx),
                    "{file}: job {job_name} runs while repository is private"
                );
            }
        }
    }
}
