// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-arch-bugtracker <command>");
        eprintln!("commands: add remove list list-package list-severity save load");
        return Ok(());
    }

    let mut tracker = sigmaos_arch_bugtracker::BugTracker::new();

    match args[0].as_str() {
        "add" => {
            if args.len() < 5 {
                return Err("usage: sigmaos-arch-bugtracker add <id> <title> <package> <severity> [description]".into());
            }
            let severity = match args[4].as_str() {
                "critical" => sigmaos_arch_bugtracker::BugSeverity::Critical,
                "high" => sigmaos_arch_bugtracker::BugSeverity::High,
                "medium" => sigmaos_arch_bugtracker::BugSeverity::Medium,
                "low" => sigmaos_arch_bugtracker::BugSeverity::Low,
                "trivial" => sigmaos_arch_bugtracker::BugSeverity::Trivial,
                _ => return Err("invalid severity".into()),
            };
            let description = if args.len() > 5 { &args[5] } else { "" };
            let bug = sigmaos_arch_bugtracker::Bug {
                id: args[1].clone(),
                title: args[2].clone(),
                description: description.to_string(),
                severity,
                status: sigmaos_arch_bugtracker::BugStatus::Open,
                package: args[3].clone(),
                created_at: chrono::Utc::now().to_rfc3339(),
                updated_at: chrono::Utc::now().to_rfc3339(),
            };
            tracker.add_bug(bug);
            println!("bug '{}' added", args[1]);
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-arch-bugtracker remove <id>".into());
            }
            tracker.remove_bug(&args[1]);
            println!("bug '{}' removed", args[1]);
        }
        "list" => {
            for (id, bug) in &tracker.bugs {
                println!(
                    "{}: {} ({}, {})",
                    id,
                    bug.title,
                    bug.package,
                    format!("{:?}", bug.severity).to_lowercase()
                );
            }
        }
        "list-package" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-arch-bugtracker list-package <package>".into());
            }
            for bug in tracker.list_by_package(&args[1]) {
                println!("{}: {}", bug.id, bug.title);
            }
        }
        "list-severity" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-arch-bugtracker list-severity <severity>".into());
            }
            let severity = match args[1].as_str() {
                "critical" => sigmaos_arch_bugtracker::BugSeverity::Critical,
                "high" => sigmaos_arch_bugtracker::BugSeverity::High,
                "medium" => sigmaos_arch_bugtracker::BugSeverity::Medium,
                "low" => sigmaos_arch_bugtracker::BugSeverity::Low,
                "trivial" => sigmaos_arch_bugtracker::BugSeverity::Trivial,
                _ => return Err("invalid severity".into()),
            };
            for bug in tracker.list_by_severity(severity) {
                println!("{}: {}", bug.id, bug.title);
            }
        }
        "save" => {
            let path = sigmaos_arch_bugtracker::BugTracker::state_path();
            tracker.save_to(&path)?;
            println!("tracker saved to {}", path.display());
        }
        "load" => {
            let path = sigmaos_arch_bugtracker::BugTracker::state_path();
            tracker = sigmaos_arch_bugtracker::BugTracker::load_from(&path)?;
            println!(
                "tracker loaded from {} ({} bugs)",
                path.display(),
                tracker.bugs.len()
            );
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
