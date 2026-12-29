// Passes the answers to the script that sets up the project.
//
// cargo-generate joins a command and its arguments into one line for the shell, so an answer must never
// be an argument: a quote or a dollar sign in it could run as a command. Each answer goes into a file.

file::write("template/answer-name", variable::get("project-name"));
file::write("template/answer-description", variable::get("description"));
file::write("template/answer-namespace", variable::get("namespace"));
file::write("template/answer-features", variable::get("features"));

system::command("node template/setup.mjs");
