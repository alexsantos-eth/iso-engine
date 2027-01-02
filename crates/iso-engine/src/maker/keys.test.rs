use std::collections::HashSet;

use super::*;

#[test]
fn every_command_has_a_name_and_a_key_of_its_own() {
    let ids: HashSet<_> = MakerCommand::LISTED.iter().map(|it| it.id()).collect();
    let keys: HashSet<_> = MakerCommand::LISTED
        .iter()
        .map(|it| it.defaults())
        .collect();
    assert_eq!(ids.len(), MakerCommand::LISTED.len());
    assert_eq!(keys.len(), MakerCommand::LISTED.len());
    assert!(!ids.contains(&None));
}

#[test]
fn every_tool_has_a_key() {
    for tool in MakerTool::ALL {
        assert!(MakerCommand::LISTED.contains(&MakerCommand::Take(tool)));
    }
}
