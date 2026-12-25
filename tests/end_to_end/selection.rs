//! Which lines, and which parts of them, are printed.

use crate::support::Workspace;

const FRUIT: &str = "red apple\npear\ngreen apple, apple\nplum\n";

fn fruit() -> Workspace {
    Workspace::new(&[("f", FRUIT)])
}

#[test]
fn invert_match_selects_the_other_lines() {
    assert_eq!(fruit().search(&["-v", "apple"]).text(), "f:2:pear\nf:4:plum\n");
    assert_eq!(fruit().search(&["-v", "-c", "apple"]).text(), "f:2\n");
    assert_eq!(
        fruit().search(&["-v", "-A1", "red|plum"]).text(),
        "f:2:pear\nf:3:green apple, apple\nf-4-plum\n"
    );
}

#[test]
fn invert_match_decides_the_exit_code() {
    let everything = fruit().search(&["-v", ""]);
    assert_eq!((everything.code, everything.text()), (Some(1), String::new()));
    assert_eq!(fruit().search(&["-v", "-l", "apple"]).text(), "f\n");
    assert_eq!(fruit().search(&["-v", "-l", "."]).code, Some(1));
}

#[test]
fn whole_words_only() {
    let workspace = Workspace::new(&[("w", "foobar\nfoo\n-foo-\nxfoo foo\nfoo_\nşfoo\n")]);
    assert_eq!(workspace.search(&["-w", "foo"]).text(), "w:2:foo\nw:3:-foo-\nw:4:xfoo foo\n");
    assert_eq!(workspace.search(&["-w", "-F", "-e", "-foo-"]).text(), "w:3:-foo-\n");
    assert_eq!(workspace.search(&["-w", "foo|foobar"]).sorted_lines().len(), 4);
    assert_eq!(workspace.search(&["-w", "-v", "foo"]).sorted_lines(), ["w:1:foobar", "w:5:foo_", "w:6:şfoo"]);
}

#[test]
fn only_matching_prints_each_match() {
    assert_eq!(fruit().search(&["-o", "app|p.a"]).text(), "f:1:app\nf:2:pea\nf:3:app\nf:3:app\n");
    assert_eq!(
        fruit().search(&["-o", "-w", "apple"]).sorted_lines(),
        ["f:1:apple", "f:3:apple", "f:3:apple"]
    );
    assert_eq!(fruit().search(&["-o", "-B1", "plum"]).text(), "f-3-green apple, apple\nf:4:plum\n");
    // As in `rg`: a line without a match has no matching part, so it is printed whole.
    assert_eq!(fruit().search(&["-o", "-v", "apple"]).text(), "f:2:pear\nf:4:plum\n");
}

#[test]
fn empty_matches_print_nothing_but_count_as_a_match() {
    let result = fruit().search(&["-o", "z*"]);
    assert_eq!((result.code, result.text()), (Some(0), String::new()));
}

#[test]
fn max_count_limits_the_lines_of_each_file() {
    let workspace = Workspace::new(&[("a", FRUIT), ("b", FRUIT)]);
    assert_eq!(workspace.search(&["-m1", "apple"]).sorted_lines(), ["a:1:red apple", "b:1:red apple"]);
    assert_eq!(workspace.search(&["-m1", "-c", "apple"]).sorted_lines(), ["a:1", "b:1"]);
    assert_eq!(workspace.search(&["-m0", "apple"]).code, Some(1));
    // As in `grep`: a match beyond the limit is shown as context.
    let with_context = workspace.search(&["-m1", "-A2", "apple", "a"]).text();
    assert_eq!(with_context, "a:1:red apple\na-2-pear\na-3-green apple, apple\n");
}

#[test]
fn several_patterns_match_lines_with_any_of_them() {
    let expected = "f:2:pear\nf:4:plum\n";
    assert_eq!(fruit().search(&["-e", "pear", "-e", "plum"]).text(), expected);
    // With -e, the first plain argument is a path.
    assert_eq!(fruit().search(&["-e", "pear", "-e", "plum", "f"]).text(), expected);
    assert_eq!(fruit().search(&["-F", "-e", "pear", "-e", "a.p"]).text(), "f:2:pear\n");
    let workspace = Workspace::new(&[("f", "--x\n")]);
    assert_eq!(workspace.search(&["-e", "--x"]).text(), "f:1:--x\n");
}

#[test]
fn multiline_matches_show_every_line_they_touch() {
    let across = r"(pear)\n.*, (apple)$";
    assert_eq!(fruit().search(&["-U", across]).text(), "f:2:pear\nf:3:green apple, apple\n");
    assert_eq!(fruit().search(&["-U", "-l", across]).text(), "f\n");
    assert_eq!(
        fruit().search(&["-U", "-B1", r"\nplum"]).text(),
        "f-2-pear\nf:3:green apple, apple\nf:4:plum\n"
    );
    assert_eq!(fruit().search(&["-U", "pear\n"]).text(), "f:2:pear\n");
    assert_eq!(fruit().search(&["-U", "^$"]).code, Some(1));

    let colored = fruit().search(&["-U", "--color=always", r"ar\ngreen"]).text();
    assert!(colored.contains("pe\x1b[1;31mar\x1b[0m\n"), "{colored}");
    assert!(colored.contains("\x1b[1;31mgreen\x1b[0m apple, apple\n"), "{colored}");
}

#[test]
fn sorted_output_has_a_fixed_order() {
    let files = ["b", "a/z", "a/b/c", "a-b", "c"].map(|name| (name, "x"));
    let workspace = Workspace::new(&files);
    let sorted = workspace.search(&["--sort", "path", "-l", "x"]).text();
    assert_eq!(sorted, "a/b/c\na/z\na-b\nb\nc\n");
    // Several paths keep the order in which they are given, also across a repository border.
    workspace.write("a/.git/HEAD", b"ref: refs/heads/main");
    let sorted = workspace.search(&["--sort", "path", "-l", "x", "c", "a", "b"]).text();
    assert_eq!(sorted, "c\na/b/c\na/z\nb\n");
}
