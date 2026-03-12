use anyhow::Result;
use clap::{Parser, Subcommand};
use std::io;

use timetrack::cmd::{Cmd, SummaryScope};

/// Command-line time tracking tool
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to input file
    #[arg(short, long)]
    file: String,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Displays the last recorded active task of today.
    LastActive,

    /// Displays a task and time summary per work day.
    Summary {
        #[command(subcommand)]
        command: Option<ScopeCommands>,
    },

    /// Displays a log of working times per work day, compatible to the input format.
    Worklog {
        #[command(subcommand)]
        command: Option<ScopeCommands>,
    },

    /// Displays a list of today's recorded tasks.
    Tasks,

    /// Displays tasks and logged times, grouped by issue key (prefix), per work day.
    TaskWorklog {
        #[command(subcommand)]
        command: Option<ScopeCommands>,
    },
}

#[derive(Subcommand, Debug)]
enum ScopeCommands {
    /// Display all available days, including today
    All,

    /// Display today
    Today,

    /// Display last completed days
    Last {
        #[arg(default_value_t = 1)]
        number: usize,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();

    let file_path = args.file.as_ref();

    let mut w = io::stdout();
    let cmd = Cmd::new();
    match &args.command {
        Some(Commands::LastActive) => cmd.last_active(&mut w, file_path)?,
        Some(Commands::Summary { command }) => cmd_summary(&cmd, &mut w, command, file_path)?,
        Some(Commands::Worklog { command }) => cmd_worklog(&cmd, &mut w, command, file_path)?,
        Some(Commands::Tasks) => cmd.tasks(&mut w, file_path)?,
        Some(Commands::TaskWorklog { command }) => {
            cmd_task_worklog(&cmd, &mut w, command, file_path)?
        }
        None => cmd.summaries(&mut w, file_path, SummaryScope::Today)?,
    }

    Ok(())
}

fn cmd_summary(
    cmd: &Cmd,
    mut w: impl io::Write,
    command: &Option<ScopeCommands>,
    file_path: &str,
) -> Result<()> {
    let scope = to_scope(command)?;
    cmd.summaries(&mut w, file_path, scope)
}

fn cmd_worklog(
    cmd: &Cmd,
    mut w: impl io::Write,
    command: &Option<ScopeCommands>,
    file_path: &str,
) -> Result<()> {
    let scope = to_scope(command)?;
    cmd.worklog(&mut w, file_path, scope)
}

fn cmd_task_worklog(
    cmd: &Cmd,
    mut w: impl io::Write,
    command: &Option<ScopeCommands>,
    file_path: &str,
) -> Result<()> {
    let scope = to_scope(command)?;
    cmd.task_worklog(&mut w, file_path, scope)
}

fn to_scope(comand: &Option<ScopeCommands>) -> Result<SummaryScope> {
    let scope = match &comand {
        Some(ScopeCommands::All) => SummaryScope::All,
        Some(ScopeCommands::Today) => SummaryScope::Today,
        Some(ScopeCommands::Last { number }) => SummaryScope::Last(*number),
        None => SummaryScope::Today,
    };

    Ok(scope)
}
