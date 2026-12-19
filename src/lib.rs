// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-session-manager2 — login session inventory and
//! save/restore state tracking.
//!
//! Parses XSessions .desktop files, queries loginctl sessions,
//! and tracks saved-session state. Inspired by GDM/SDDM session
//! chooser and systemd-logind conventions.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct XSession {
    pub id: String, // desktop file stem
    pub name: String,
    pub exec: String,
    pub desktop_file: PathBuf,
    pub try_exec: String,
    pub hidden: bool,
    pub no_display: bool,
    pub is_current: bool,
}

#[derive(Debug, Clone)]
pub struct LoginSession {
    pub id: u32,
    pub uid: u32,
    pub user: String,
    pub seat: String,
    pub tty: String,
    pub state: String,   // active/online/closing...
    pub service: String, // session leader unit (e.g. cinnamon-session)
    pub desktop: String,
    pub type_: String, // x11/wayland/tty
}

/// Parse `loginctl list-sessions` rows.
pub fn parse_sessions(text: &str) -> Vec<LoginSession> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 5 {
            continue;
        }
        let Ok(id) = t[0].parse() else { continue };
        out.push(LoginSession {
            id,
            uid: t[1].parse().unwrap_or(0),
            user: t[2].to_string(),
            seat: t[3].to_string(),
            tty: t[4].to_string(),
            state: t.get(5).unwrap_or(&"").to_string(),
            service: t.get(6).unwrap_or(&"").to_string(),
            desktop: t.get(7).unwrap_or(&"").to_string(),
            type_: t.get(8).unwrap_or(&"").to_string(),
        });
    }
    out
}

/// Parse `loginctl show-session <id> -p Key` output.
pub fn parse_show(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            m.insert(k.to_string(), v.to_string());
        }
    }
    m
}

/// Parse an XSessions .desktop file.
pub fn parse_xsession(path: &Path) -> Option<XSession> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut name = path.file_stem()?.to_string_lossy().to_string();
    let mut exec = String::new();
    let mut try_exec = String::new();
    let mut hidden = false;
    let mut no_display = false;
    for raw in text.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        match k.trim() {
            "Name" => name = v.trim().to_string(),
            "Exec" => exec = v.trim().to_string(),
            "TryExec" => try_exec = v.trim().to_string(),
            "Hidden" => hidden = v.trim() == "true",
            "NoDisplay" => no_display = v.trim() == "true",
            _ => {}
        }
    }
    Some(XSession {
        id: path.file_stem()?.to_string_lossy().to_string(),
        name,
        exec,
        desktop_file: path.to_path_buf(),
        try_exec,
        hidden,
        no_display,
        is_current: false,
    })
}

/// Scan XSessions dirs.
pub fn scan_xsessions(dirs: &[PathBuf]) -> Vec<XSession> {
    let mut out = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) == Some("desktop") {
                if let Some(s) = parse_xsession(&p) {
                    out.push(s);
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Mark current session by matching desktop id.
pub fn mark_current(sessions: &mut [XSession], current_id: &str) {
    for s in sessions.iter_mut() {
        s.is_current = s.id == current_id || s.exec.contains(current_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parses_loginctl() {
        let t = "2 1000 user seat0 tty7 active no - x11\n3 0 root - - closing no - tty\n";
        let s = parse_sessions(t);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].user, "user");
        assert_eq!(s[0].type_, "x11");
        assert_eq!(s[1].state, "closing");
    }

    #[test]
    fn parses_desktop() {
        let d = std::env::temp_dir().join("sm-xs");
        fs::create_dir_all(&d).unwrap();
        let f = d.join("xfce.desktop");
        fs::write(
            &f,
            "[Desktop Entry]\nType=XSession\nName=XFCE\nExec=startxfce4\n",
        )
        .unwrap();
        let s = parse_xsession(&f).unwrap();
        assert_eq!(s.name, "XFCE");
        assert_eq!(s.exec, "startxfce4");
        fs::remove_dir_all(&d).ok();
    }
}
