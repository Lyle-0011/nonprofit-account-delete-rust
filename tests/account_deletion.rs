use nonprofit_account_delete::{deletion_decision, DeleteDecision};

#[test]
fn deletion_requires_explicit_confirmation() {
    assert_eq!(deletion_decision(false, 4, 2), DeleteDecision::RefuseWithoutConfirmation);
    assert_eq!(deletion_decision(true, 4, 2), DeleteDecision::Ready);
}

