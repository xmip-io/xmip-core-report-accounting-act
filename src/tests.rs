use report::fixture::{Composed, held_to_its_words};
use report::{AtRest, Behind, Regulations, State, Tally};

use crate::AccountingAct;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(AccountingAct))
            .expect("held"),
    );
}

#[test]
fn every_requirement_is_a_gap_closed_outside_xmip() {
    let composed = Composed::of("");
    let probed = composed.probed_with(&AccountingAct);
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 0,
            gap: 5,
            not_applicable: 0,
        }
    );
}

#[test]
fn where_it_is_kept_rests_on_each_server_and_the_storage_nodes() {
    let composed = Composed::of("[storage]\nnodes = [\"storage-1.example:7443\"]\n")
        .kept("runtime", AtRest::Server("postgresql"))
        .kept("audit", AtRest::StorageNodes);
    let probed = composed.probed_with(&AccountingAct);
    let found = &probed
        .requirement("Kept in Sweden, or where 3 a § allows")
        .expect("asked")
        .finding;
    assert_eq!(found.state(), State::Gap);
    assert_eq!(
        found.behind(),
        [
            Behind::setting("runtime.storage", "postgresql"),
            Behind::setting("storage.nodes", "storage-1.example:7443"),
        ]
    );
}
