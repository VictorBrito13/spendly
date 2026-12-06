use std::collections::HashSet;

use spendly_backend::features::imports::domain::{ImportRowStatus, classify_external_id};

#[test]
fn given_target_already_has_external_id_when_previewed_then_duplicate() {
    let existing: HashSet<String> = ["import:v1:target".to_string()].into_iter().collect();
    let mut seen = HashSet::new();
    assert_eq!(
        classify_external_id("import:v1:target", &existing, &mut seen),
        ImportRowStatus::Duplicate
    );
}

#[test]
fn given_earlier_row_in_batch_when_classified_then_duplicate() {
    let existing = HashSet::new();
    let mut seen = HashSet::new();
    assert_eq!(
        classify_external_id("import:v1:same", &existing, &mut seen),
        ImportRowStatus::New
    );
    assert_eq!(
        classify_external_id("import:v1:same", &existing, &mut seen),
        ImportRowStatus::Duplicate
    );
}
