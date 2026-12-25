use super::*;

#[test]
fn an_unknown_type_is_refused_with_a_hint() {
    assert!(filter(&[], &["rust".to_owned()], &[]).is_ok());
    let error = filter(&[], &["no-such-type".to_owned()], &[]).unwrap_err().to_string();
    assert!(error.contains("no-such-type") && error.contains("--type-list"), "{error}");
}

#[test]
fn every_listed_type_is_accepted() {
    let mut list = Vec::new();
    print_list(&[], &mut list).unwrap();
    let list = String::from_utf8(list).unwrap();
    assert!(list.contains("rust: *.rs\n"));

    let names: Vec<_> = list.lines().map(|line| line.split(':').next().unwrap().to_owned()).collect();
    assert!(filter(&[], &names, &[]).is_ok());
}
