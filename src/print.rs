use std::collections::BTreeMap;
use std::io;
use std::ops::Sub;
use std::time::Duration;

use crate::taskregistry::TaskRegistry;
use chrono::{DateTime, FixedOffset};
use regex::Regex;

pub fn tasks(mut w: impl io::Write, registry: &TaskRegistry) -> io::Result<()> {
    let tasks = registry.get_tasks();

    writeln!(&mut w, "#\ttime\ttask name")?;
    for (n, task) in tasks.iter().enumerate().skip(1) {
        writeln!(&mut w, "{}\t{}", n, task)?;
    }
    writeln!(
        &mut w,
        "\t{}\ttotal work time",
        format_duration(&registry.get_work_duration())
    )?;
    Ok(())
}

pub fn day_summary(mut w: impl io::Write, registry: &TaskRegistry) -> io::Result<()> {
    writeln!(
        &mut w,
        "=== {:?}",
        registry.get_start_time().unwrap().date_naive()
    )?;

    let tasks = registry.get_tasks();

    for (n, task) in tasks.iter().enumerate() {
        match n {
            0 => writeln!(&mut w, "\t{}", task)?,
            _ => writeln!(&mut w, "{}\t{}", n, task)?,
        }
    }

    writeln!(
        &mut w,
        "-- Work time: {}",
        format_duration(&registry.get_work_duration())
    )?;

    writeln!(&mut w, "-- Work hours:")?;
    writeln!(&mut w, "on   \toff  \ttime \tpause")?;
    let mut last_off: Option<DateTime<FixedOffset>> = None;
    for (on, off) in registry.get_work_times() {
        let delta = format_duration(&off.sub(*on).to_std().unwrap());
        let pause = match last_off {
            Some(last_off) => format_duration(&on.sub(last_off).to_std().unwrap()),
            None => "".to_string(),
        };
        last_off = Some(*off);
        writeln!(
            &mut w,
            "{}\t{}\t{}\t{}",
            on.format("%H:%M"),
            off.format("%H:%M"),
            delta,
            pause
        )?;
    }

    Ok(())
}

pub fn worklog(mut w: impl io::Write, registry: &TaskRegistry) -> io::Result<()> {
    let mut first = true;
    for (on, off) in registry.get_work_times() {
        let on_label;
        if first {
            first = false;
            on_label = "on";
            writeln!(&mut w, "# {}", on.format("%A, %B %e"))?;
        } else {
            on_label = "resume";
        }
        writeln!(&mut w, "{}\t{}", on.format("%FT%R%z"), on_label)?;
        writeln!(&mut w, "{}\toff", off.format("%FT%R%z"))?;
    }

    Ok(())
}

pub fn task_worklog(mut w: impl io::Write, registry: &TaskRegistry) -> io::Result<()> {
    let re = Regex::new(r"^([A-Z]{3,8}-\d{1,8})(\s+|:\s+|-)").unwrap();

    let mut issues = BTreeMap::new();
    for task in registry.get_tasks().iter().skip(1) {
        let issue = if let Some(caps) = re.captures(&task.name) {
            caps[1].to_string()
        } else {
            "<default>".to_string()
        };
        issues
            .entry(issue)
            .and_modify(|d| *d = *d + task.duration)
            .or_insert(task.duration);
    }

    writeln!(
        &mut w,
        "=== {:?}",
        registry.get_start_time().unwrap().date_naive()
    )?;

    for (issue, duration) in issues {
        writeln!(&mut w, "\t{}\t{}", format_duration(&duration), issue)?;
    }

    writeln!(
        &mut w,
        "-- Work time: {}",
        format_duration(&registry.get_work_duration())
    )?;

    Ok(())
}

fn format_duration(work_time: &Duration) -> String {
    let secs = work_time.as_secs();
    let mins = secs / 60;
    let m = mins % 60;
    let h = mins / 60;
    format!("{:02}:{:02}", h, m)
}
