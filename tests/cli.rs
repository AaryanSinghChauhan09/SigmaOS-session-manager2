// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_session_manager2::{parse_sessions, parse_show};

#[test]
fn parse_sessions_and_show_extract_fields() {
    // Arrange
    let listing = "1 1000 sigma seat0 tty1\n";
    let show = "Id=1\nUser=sigma\nType=wayland\n";

    // Act
    let sessions = parse_sessions(listing);
    let details = parse_show(show);

    // Assert
    assert_eq!(sessions.len(), 1);
    assert_eq!(details.get("User").map(String::as_str), Some("sigma"));
}
