use crate::clock::Clock;
use crate::fileread::{DayCollector, LogLines};
use crate::print;
use anyhow::{Context, Result};
use std::collections::VecDeque;
use std::fs::File;
use std::io;
use std::io::BufRead;

pub enum SummaryScope {
    All,
    Today,
    Last(usize),
}

pub struct Cmd {
    clock: Clock,
}

impl Cmd {
    pub fn new() -> Self {
        Self {
            clock: Clock::new(),
        }
    }
    
    pub fn with_clock(clock: Clock) -> Self {
        Self { clock }
    }

    pub fn last_active(&self, mut w: impl io::Write, path: &str) -> Result<()> {
        let file = File::open(path).with_context(|| format!("Could not read file {}", path))?;
        let lines = io::BufReader::new(file).lines();
        let lines = LogLines::new(lines);
        let mut day_collector = DayCollector::new(self.clock.clone(), lines);

        let last_active = match day_collector.today() {
            Some(day_result) => {
                let tasks = day_result?.tasks;
                tasks.get_last_active()
            }
            None => None,
        };

        if last_active.is_some() {
            writeln!(&mut w, "{}", last_active.unwrap().name)?;
        }

        Ok(())
    }

    pub fn tasks(&self, mut w: impl io::Write, path: &str) -> Result<()> {
        let file = File::open(path).with_context(|| format!("Could not read file {}", path))?;
        let lines = io::BufReader::new(file).lines();
        let lines = LogLines::new(lines);
        let mut day_collector = DayCollector::new(self.clock.clone(), lines);

        match day_collector.today() {
            Some(day_result) => {
                let registry = day_result?.tasks;
                print::tasks(&mut w, &registry)?;
            }
            None => {}
        };

        Ok(())
    }

    pub fn summaries(&self, mut w: impl io::Write, path: &str, scope: SummaryScope) -> Result<()> {
        let file = File::open(path).with_context(|| format!("Could not read file {}", path))?;
        let lines = io::BufReader::new(file).lines();
        let lines = LogLines::new(lines);
        let mut day_collector = DayCollector::new(self.clock.clone(), lines);

        match scope {
            SummaryScope::All => {
                for day in day_collector {
                    let day = day?;
                    print::day_summary(&mut w, &day.tasks)?;
                    writeln!(&mut w)?;
                }
            }
            SummaryScope::Today => {
                if let Some(day) = day_collector.today() {
                    let day = day?;
                    print::day_summary(&mut w, &day.tasks)?;
                    writeln!(&mut w)?;
                }
            }
            SummaryScope::Last(n) => {
                let mut days = VecDeque::with_capacity(n);

                for day in day_collector {
                    let day = day?;
                    if !day.in_progress {
                        if days.len() == n {
                            days.pop_front();
                        }
                        days.push_back(day.tasks);
                    }
                }

                for tasks in days {
                    print::day_summary(&mut w, &tasks)?;
                    writeln!(&mut w)?;
                }
            }
        };

        Ok(())
    }

    pub fn worklog(&self, mut w: impl io::Write, path: &str, scope: SummaryScope) -> Result<()> {
        let file = File::open(path).with_context(|| format!("Could not read file {}", path))?;
        let lines = io::BufReader::new(file).lines();
        let lines = LogLines::new(lines);
        let mut day_collector = DayCollector::new(self.clock.clone(), lines);

        match scope {
            SummaryScope::All => {
                for day in day_collector {
                    let day = day?;
                    print::worklog(&mut w, &day.tasks)?;
                    writeln!(&mut w)?;
                }
            }
            SummaryScope::Today => {
                if let Some(day) = day_collector.today() {
                    let day = day?;
                    print::worklog(&mut w, &day.tasks)?;
                    writeln!(&mut w)?;
                }
            }
            SummaryScope::Last(n) => {
                let mut days = VecDeque::with_capacity(n);

                for day in day_collector {
                    let day = day?;
                    if !day.in_progress {
                        if days.len() == n {
                            days.pop_front();
                        }
                        days.push_back(day.tasks);
                    }
                }

                for tasks in days {
                    print::worklog(&mut w, &tasks)?;
                    writeln!(&mut w)?;
                }
            }
        };

        Ok(())
    }
}
