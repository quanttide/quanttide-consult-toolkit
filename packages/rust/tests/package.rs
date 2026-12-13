use quanttide_consult::{DOMAIN, VERSION};

#[test]
fn version_matches_manifest() {
    assert_eq!(VERSION, "0.1.0-alpha.3");
}

#[test]
fn domain_name() {
    assert_eq!(DOMAIN, "consulting-management");
}
