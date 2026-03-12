use anyhow::{anyhow, Context, Result};
use std::collections::VecDeque;
use std::error::Error;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::path::Path;

use crate::clock::Clock;
use crate::cmd::SummaryScope;
use crate::taskregistry::{TaskRegistry, TaskRegistryBuilder};
use crate::timelog::TimelogEntry;
use std::fmt::Debug;
use std::iter::Enumerate;

#[derive(Eq, PartialEq, Debug, Clone)]
pub enum LogLine {
    Entry(TimelogEntry),
    Ignored(String),
}

impl LogLine {
    pub fn from_str(line: &str) -> Result<LogLine> {
        if line.is_empty() || line.starts_with('#') {
            return Ok(LogLine::Ignored(line.to_owned()));
        }

        let entry = TimelogEntry::parse_from_str(line)?;
        Ok(LogLine::Entry(entry))
    }
}

pub struct LogLines<T> {
    lines: Enumerate<T>,
}

impl<T, E> LogLines<T>
where
    T: Iterator<Item = Result<String, E>>,
    E: Error + Send + Sync + 'static,
{
    pub fn new(src: T) -> LogLines<T> {
        LogLines {
            lines: src.enumerate(),
        }
    }
}

impl<T, E> Iterator for LogLines<T>
where
    T: Iterator<Item = Result<String, E>>,
    E: Error + Send + Sync + 'static,
{
    type Item = (usize, Result<LogLine>);

    fn next(&mut self) -> Option<Self::Item> {
        self.lines.next().map(|(n, line)| {
            let line_nr = n + 1;
            let line = line
                .with_context(|| format!("Could not read line nr. {}", line_nr))
                .and_then(|line| LogLine::from_str(line.as_str()));
            (line_nr, line)
        })
    }
}

#[derive(Debug, Clone)]
pub struct DayCollection {
    pub tasks: TaskRegistry,
    pub lines: Vec<(usize, LogLine)>,
    pub in_progress: bool,
}

pub struct DayCollector<I> {
    clock: Clock,
    it: I,
    builder: TaskRegistryBuilder,
    done: bool,
    buffer: Vec<(usize, LogLine)>,
    lookahead: usize,
}

impl<I> DayCollector<I>
where
    I: Iterator<Item = (usize, Result<LogLine>)>,
{
    pub fn new(clock: Clock, it: I) -> DayCollector<I> {
        DayCollector {
            clock,
            it,
            builder: TaskRegistryBuilder::new(),
            done: false,
            buffer: Vec::new(),
            lookahead: 0,
        }
    }

    pub fn for_scope<F>(&mut self, scope: SummaryScope, mut func: F) -> Result<()>
    where
        F: FnMut(TaskRegistry) -> Result<()>,
    {
        match scope {
            SummaryScope::All => {
                for day in self {
                    func(day?.tasks)?
                }
            }
            SummaryScope::Today => {
                if let Some(tasks) = self.tasks_today()? {
                    func(tasks)?
                }
            }
            SummaryScope::Last(n) => {
                for tasks in self.tasks_last_days(n)? {
                    func(tasks)?
                }
            }
        };

        Ok(())
    }

    fn today(&mut self) -> Result<Option<DayCollection>> {
        let last_day = self.try_fold(None, |_, day_result| day_result.map(Some))?;
        Ok(last_day.filter(|day| day.in_progress))
    }

    pub fn tasks_today(&mut self) -> Result<Option<TaskRegistry>> {
        self.today().map(|today| today.map(|day| day.tasks))
    }

    fn last_days(&mut self, n: usize) -> Result<Vec<DayCollection>> {
        let mut days = VecDeque::with_capacity(n);

        for day in self {
            let day = day?;
            if !day.in_progress {
                if days.len() == n {
                    days.pop_front();
                }
                days.push_back(day);
            }
        }
        Ok(days.into())
    }

    fn tasks_last_days(&mut self, n: usize) -> Result<Vec<TaskRegistry>> {
        self.last_days(n)
            .map(|days| days.into_iter().map(|day| day.tasks).collect())
    }

    fn process_eof(&mut self) -> Option<Result<DayCollection>> {
        self.done = true;
        let lines: Vec<(usize, LogLine)> = self.buffer.drain(..).collect();
        if !lines.is_empty() {
            let (tasks, in_progress) = self.builder.finish(&self.clock);
            let result = DayCollection {
                tasks,
                lines,
                in_progress,
            };
            Some(Ok(result))
        } else {
            None
        }
    }

    fn process_next_line(&mut self, n: usize, log_line: LogLine) -> Option<Result<DayCollection>> {
        self.buffer.push((n + 1, log_line.clone()));

        match log_line {
            LogLine::Entry(entry) => {
                let result = match self.builder.add_entry(&entry) {
                    Err(err) => Some(Err(anyhow!(
                        "{} (while processing {:?} in line {})",
                        err,
                        entry,
                        n
                    ))),
                    Ok(tasks_opt) => tasks_opt
                        .map(|tasks| {
                            let len = self.buffer.len() - self.lookahead - 1;
                            let lines: Vec<(usize, LogLine)> = self.buffer.drain(..len).collect();
                            let result = DayCollection {
                                tasks: tasks.clone(),
                                lines,
                                in_progress: false,
                            };

                            result
                        })
                        .map(|res| Ok(res)),
                };

                self.lookahead = 0;
                result
            }
            LogLine::Ignored(line) => {
                if self.lookahead > 0 || !line.is_empty() {
                    self.lookahead += 1;
                }
                None
            }
        }
    }
}

impl<I> Iterator for DayCollector<I>
where
    I: Iterator<Item = (usize, Result<LogLine>)>,
{
    type Item = Result<DayCollection>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        loop {
            let next = self.it.next();

            let (n, line) = match next {
                None => return self.process_eof(),
                Some((n, line_res)) => match line_res {
                    Err(err) => {
                        return Some(
                            Err(err).with_context(|| format!("Input error on line {}", n)),
                        );
                    }
                    Ok(line) => (n, line),
                },
            };

            let result = self.process_next_line(n, line);
            if result.is_some() {
                return result;
            }
        }
    }
}

pub fn read_log_lines<P>(filename: P) -> io::Result<LogLines<io::Lines<io::BufReader<File>>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(LogLines::new(io::BufReader::new(file).lines()))
}
