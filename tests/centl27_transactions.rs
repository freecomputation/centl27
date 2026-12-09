// SPDX-License-Identifier: AGPL-3.0-only
use centl_web::{evaluate, Session};

#[test]
fn failed_cell_preserves_variables_and_history() {
    let mut session = Session::new();
    evaluate("x = 7", &mut session).unwrap();
    let history = session.history.len();
    let before = format!("{:?}", session.variables.get("x"));
    assert!(evaluate("x = 99; :centl27-invalid-command", &mut session).is_err());
    assert_eq!(format!("{:?}", session.variables.get("x")), before);
    assert_eq!(session.history.len(), history);
}

#[test]
fn successful_cell_commits_as_one_history_entry() {
    let mut session = Session::new();
    let before = session.history.len();
    let result = evaluate("x = 7; x + 1", &mut session).unwrap();
    assert_eq!(result.exact_rational.unwrap().to_string(), "8");
    assert_eq!(session.history.len(), before + 1);
    assert!(session.variables.contains_key("x"));
}
