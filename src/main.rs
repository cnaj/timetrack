use anyhow::{anyhow, Result};
use clap::{App, Arg, ArgMatches, SubCommand};
use std::io;

use timetrack::cmd::{Cmd, SummaryScope};

fn main() -> Result<()> {
    let matches = App::new("timetrack")
        .about("Command-line time tracking tool")
        .arg(
            Arg::with_name("file")
                .short("f")
                .long("file")
                .value_name("FILE")
                .help("Path to input file")
                .required(true)
                .takes_value(true),
        )
        .subcommand(
            SubCommand::with_name("last-active")
                .about("Displays the last recorded active task of today"),
        )
        .subcommand(
            SubCommand::with_name("summary")
                .about("Displays a task and time summary per work day.")
                .subcommand(
                    SubCommand::with_name("all")
                        .about("Displays tasks for all available days, including today"),
                )
                .subcommand(SubCommand::with_name("today").about("Displays tasks for today"))
                .subcommand(
                    SubCommand::with_name("last")
                        .about("Displays tasks of the last completed days")
                        .arg(Arg::with_name("number").default_value("1")),
                ),
        )
        .subcommand(
            SubCommand::with_name("worklog")
                .about(
                    "Displays a log of working times per work day, compatible to the input format.",
                )
                .subcommand(
                    SubCommand::with_name("all")
                        .about("Displays work log for all available days, including today"),
                )
                .subcommand(SubCommand::with_name("today").about("Displays work log for today"))
                .subcommand(
                    SubCommand::with_name("last")
                        .about("Displays work log of the last completed days")
                        .arg(Arg::with_name("number").default_value("1")),
                ),
        )
        .subcommand(
            SubCommand::with_name("tasks").about("Displays a list of today's recorded tasks"),
        )
        .get_matches();

    let file_path = matches.value_of("file").unwrap();

    let mut w = io::stdout();
    let cmd = Cmd::new();
    match matches.subcommand() {
        ("last-active", Some(_)) => cmd.last_active(&mut w, file_path)?,
        ("summary", Some(sub_matches)) => cmd_summary(&cmd, &mut w, sub_matches, file_path)?,
        ("worklog", Some(sub_matches)) => cmd_worklog(&cmd, &mut w, sub_matches, file_path)?,
        ("tasks", Some(_)) => cmd.tasks(&mut w, file_path)?,
        _ => cmd.summaries(&mut w, file_path, SummaryScope::Today)?,
    };

    Ok(())
}

fn cmd_summary(
    cmd: &Cmd,
    mut w: impl io::Write,
    matches: &ArgMatches,
    file_path: &str,
) -> Result<()> {
    let scope = to_scope(matches)?;
    cmd.summaries(&mut w, file_path, scope)
}

fn cmd_worklog(
    cmd: &Cmd,
    mut w: impl io::Write,
    matches: &ArgMatches,
    file_path: &str,
) -> Result<()> {
    let scope = to_scope(matches)?;
    cmd.worklog(&mut w, file_path, scope)
}

fn to_scope(matches: &ArgMatches) -> Result<SummaryScope> {
    let scope = match matches.subcommand() {
        ("all", Some(_)) => SummaryScope::All,
        ("today", Some(_)) => SummaryScope::Today,
        ("last", Some(last_matches)) => match last_matches.value_of("number") {
            None => SummaryScope::Last(1),
            Some(number) => match number.parse::<usize>() {
                Ok(n) => SummaryScope::Last(n),
                Err(e) => return Err(anyhow!("Invalid number given: {}", e)),
            },
        },
        _ => SummaryScope::Today,
    };

    Ok(scope)
}
