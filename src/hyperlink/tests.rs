use super::*;

#[test]
fn drives_and_shares_become_addresses() {
    assert_eq!(address(Path::new(r"\\?\C:\a b\c.rs")), "file:///C:/a%20b/c.rs");
    assert_eq!(address(Path::new(r"\\?\UNC\server\share\c.rs")), "file://server/share/c.rs");
}
