use super::*;

#[test]
fn broken_globs_are_refused() {
    let base = Path::new(CURRENT_DIRECTORY);
    assert!(filter(&["*.rs".to_owned(), "!target/**".to_owned()], base).is_ok());
    assert!(filter(&["{a".to_owned()], base).is_err());
}

#[test]
fn base_is_the_current_directory_as_written_in_the_root() {
    // Tests run in the package directory, which contains `src`.
    let current = std::env::current_dir().unwrap();
    let name = Path::new(current.file_name().unwrap());

    assert_eq!(base(Path::new("src")), Path::new("."));
    assert_eq!(base(Path::new("missing")), Path::new("."));
    assert_eq!(base(&current.join("src")), current);
    assert_eq!(base(current.parent().unwrap()), current);
    assert_eq!(base(Path::new("..")), Path::new("..").join(name));
    assert_eq!(base(&Path::new("..").join(name).join("src")), Path::new("..").join(name));
}
