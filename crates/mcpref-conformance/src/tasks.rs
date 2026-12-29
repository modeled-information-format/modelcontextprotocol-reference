//! The tools that the suite calls to test tasks.

use std::panic::resume_unwind;
use std::time::Duration;

use mcpref_core::CallContext;
use mcpref_input::{Reply, form};
use mcpref_tasks::{MaybeTask, Task, TaskContext};
use mcpref_tools::{ReadTool, Registry, Text, ToolError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::tools::{Nothing, ask_name, text, tool};

const TWO_MINUTES: Duration = Duration::from_secs(120);

pub fn register(registry: &mut Registry) {
    registry
        .read(Greet)
        .read(Compute)
        .read(Failing)
        .read(Breaking)
        .read(Delete)
        .read(AskBoth)
        .read(AskFirst);
}

/// A tool with arguments that changes nothing outside this server.
macro_rules! tool_with {
    ($tool:ident, $name:expr, $input:ident, $sample:expr, $output:ty, |$given:ident, $context:ident| $work:expr) => {
        impl ReadTool for $tool {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "A tool for the conformance suite.";
            const OPEN_WORLD: bool = false;
            type Input = $input;
            type Output = $output;

            fn sample() -> $input {
                $sample
            }

            async fn run(
                &self,
                $given: $input,
                $context: CallContext,
            ) -> Result<$output, ToolError> {
                $work
            }
        }
    };
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Person {
    name: String,
}

struct Greet;
tool_with!(
    Greet,
    "greet",
    Person,
    Person {
        name: "Ana".to_owned()
    },
    Text,
    |given, _context| Ok(Text(format!("Hello, {}!", given.name)))
);

#[derive(Serialize, Deserialize, JsonSchema)]
struct Sum {
    seconds: u64,
    #[serde(default)]
    label: String,
}

impl Sum {
    async fn work(self) -> Result<Text, ToolError> {
        tokio::time::sleep(Duration::from_secs(self.seconds)).await;
        Ok(Text(format!("{} is done", self.label)))
    }
}

/// Work that takes no time needs no task.
struct Compute;
tool_with!(
    Compute,
    "slow_compute",
    Sum,
    Sum {
        seconds: 0,
        label: "sample".to_owned()
    },
    MaybeTask<Text>,
    |given, context| {
        if given.seconds == 0 || !context.background.is_offered() {
            return given.work().await.map(MaybeTask::Now);
        }
        Ok(MaybeTask::Later(Task::new(TWO_MINUTES, |_| given.work())))
    }
);

struct Failing;
tool!(Failing, "failing_job", Task<Text>, |self, _context| {
    Ok(Task::new(TWO_MINUTES, |_| async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        Err(ToolError::new("the job failed"))
    }))
});

/// Ends as a fault in the server does, without the noise of one.
struct Breaking;
tool!(
    Breaking,
    "protocol_error_job",
    Task<Text>,
    |self, _context| Ok(Task::new(TWO_MINUTES, |_| async {
        resume_unwind(Box::new(()))
    }))
);

#[derive(Serialize, Deserialize, JsonSchema)]
struct Target {
    filename: String,
}

#[derive(Deserialize, JsonSchema)]
struct Sure {
    confirm: bool,
}

fn is_sure(context: &CallContext, question: &str) -> Result<bool, ToolError> {
    let reply = form::<Sure>(context, "confirm", question)?;
    Ok(matches!(reply, Reply::Accepted(Sure { confirm: true })))
}

struct Delete;
tool_with!(
    Delete,
    "confirm_delete",
    Target,
    Target {
        filename: "a.txt".to_owned()
    },
    Task<Text>,
    |given, _context| {
        let work = |task: TaskContext| async move {
            let name = given.filename;
            let question = format!("Delete {name}?");
            let is_sure = task.ask(|context| is_sure(context, &question)).await?;
            let end = if is_sure { "deleted" } else { "kept" };
            Ok(Text(format!("{name}: {end}")))
        };
        Ok(Task::new(TWO_MINUTES, work))
    }
);

struct AskBoth;
tool!(AskBoth, "multi_input", Task<Text>, |self, _context| {
    let work = |task: TaskContext| async move {
        let ask = |context: &CallContext| {
            let name = ask_name(context, "name", "What is your name?");
            let is_sure = is_sure(context, "Go on?");
            Ok((name?, is_sure?))
        };
        let (name, _) = task.ask(ask).await?;
        Ok(Text(format!("Hello, {name}!")))
    };
    Ok(Task::new(TWO_MINUTES, work))
});

/// Asks before the task, and not in it.
struct AskFirst;
tool!(
    AskFirst,
    "test_tool_with_task",
    Task<Text>,
    |self, context| {
        let name = ask_name(&context, "user_name", "What is your name?")?;
        let work = |_| async move { Ok(text(&format!("Hello, {name}!"))) };
        Ok(Task::new(TWO_MINUTES, work))
    }
);
