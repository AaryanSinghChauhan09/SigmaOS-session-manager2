// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use sigmaos_session_manager2::*;
use std::path::PathBuf;
use std::process::Command;

fn sh(args: &[&str]) -> String {
    Command::new("loginctl")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn main() {
    let dirs = vec![
        PathBuf::from("/usr/share/xsessions"),
        PathBuf::from("/usr/share/wayland-sessions"),
    ];
    let mut xs = scan_xsessions(&dirs);
    let current = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_lowercase();
    mark_current(&mut xs, &current);
    println!("xsessions: {}", xs.len());
    for s in &xs {
        println!(
            "  {} [{}] {}",
            s.id,
            if s.is_current { "*" } else { " " },
            s.exec
        );
    }
    let sessions = parse_sessions(&sh(&["list-sessions", "--no-legend"]));
    println!("loginctl sessions: {}", sessions.len());
    for s in &sessions {
        println!(
            "  #{} {}@{} {} {} {}",
            s.id, s.user, s.seat, s.state, s.service, s.type_
        );
    }
}
