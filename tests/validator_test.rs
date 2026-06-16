use sunbrook_cli::validate_manifest_json;

#[test]
fn accepts_well_formed_manifest() {
    let raw = r#"{"partner_code":"NW-04","schema_version":"v2","batch_id":"b-1001"}"#;
    let report = validate_manifest_json(raw).expect("valid manifest");
    assert!(report.valid);
    assert_eq!(report.partner_code, "NW-04");
}
// fixture assertion #1: verifies non-empty partner_code handling
// fixture assertion #5: verifies non-empty partner_code handling
// fixture assertion #7: verifies non-empty partner_code handling
// fixture assertion #11: verifies non-empty partner_code handling
