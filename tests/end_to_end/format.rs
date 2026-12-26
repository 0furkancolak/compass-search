//! How the found lines are written.

use crate::support::Workspace;

const FRUIT: &str = "red apple\npear\ngreen apple, apple\nplum\n";

fn fruit() -> Workspace {
    Workspace::new(&[("f", FRUIT)])
}

#[test]
fn column_points_to_the_first_match() {
    assert_eq!(fruit().search(&["--column", "-A1", "apple", "-m1"]).text(), "f:1:5:red apple\nf-2-pear\n");
    assert_eq!(
        fruit().search(&["--column", "-o", "apple"]).text(),
        "f:1:5:apple\nf:3:7:apple\nf:3:14:apple\n"
    );
    // A line without a match has no column.
    assert_eq!(fruit().search(&["--column", "-v", "p[el]"]).text(), "");
    assert_eq!(fruit().search(&["--column", "-v", "e"]).text(), "f:4:plum\n");
}

#[test]
fn vimgrep_prints_a_line_for_each_match() {
    let expected = "f:1:5:red apple\nf:3:7:green apple, apple\nf:3:14:green apple, apple\n";
    assert_eq!(fruit().search(&["--vimgrep", "apple"]).text(), expected);
}

#[test]
fn replacements_appear_only_in_the_output() {
    let workspace = fruit();
    let search = |arguments: &[&str]| workspace.search(arguments).text();
    assert_eq!(search(&["-r", "<$0>", "app(le)"]), "f:1:red <apple>\nf:3:green <apple>, <apple>\n");
    assert_eq!(
        search(&["-r", "${end}$1!", "(p)l(?P<end>.)"]),
        "f:1:red apep!\nf:3:green apep!, apep!\nf:4:up!m\n"
    );
    assert_eq!(search(&["-o", "-r", "$1", "(gr|r)e"]), "f:1:r\nf:3:gr\n");
    assert_eq!(search(&["-r", "", "p"]), "f:1:red ale\nf:2:ear\nf:3:green ale, ale\nf:4:lum\n");
    assert_eq!(search(&["-r", "X", "-C1", "plum"]), "f-3-green apple, apple\nf:4:X\n");
    // Columns refer to the text as printed.
    assert_eq!(search(&["-r", "Z", "--vimgrep", "app", "-m2"]).lines().last(), Some("f:3:12:green Zle, Zle"));
    assert_eq!(search(&["-r", "<$1>", "-e", "(pea)", "-e", "(plu)"]), "f:2:<pea>r\nf:4:<plu>m\n");
    assert_eq!(std::fs::read_to_string(workspace.path().join("f")).unwrap(), FRUIT);
}

#[test]
fn replaced_text_is_highlighted_and_shortened() {
    let colored = fruit().search(&["-r", "X", "--color=always", "um"]).text();
    assert!(colored.ends_with("pl\x1b[1;31mX\x1b[0m\n"), "{colored:?}");
    let workspace = Workspace::new(&[("f", &format!("{}b{}", "a".repeat(100), "c".repeat(100)))]);
    let short = workspace.search(&["-r", "<long text>", "--max-columns=20", "b"]).text();
    assert!(short.contains("aaaaa<long text>cccc [") && short.len() < 90, "{short}");
}

#[test]
fn stats_follow_the_output() {
    let workspace = Workspace::new(&[("a", FRUIT), ("b", "none\n")]);
    let result = workspace.search(&["--stats", "apple"]);
    let text = result.text();
    let (lines, stats) = text.split_once("\n\n").unwrap();
    assert_eq!(lines, "a:1:red apple\na:3:green apple, apple");
    assert!(
        stats.starts_with(
            "3 matches\n2 matched lines\n1 files contained matches\n2 files searched\n44 bytes searched\n"
        ),
        "{stats}"
    );
    assert!(stats.trim_end().ends_with("seconds total"), "{stats}");

    let nothing = workspace.search(&["--stats", "kiwi"]);
    assert_eq!(nothing.code, Some(1));
    assert!(nothing.text().starts_with("\n0 matches\n"), "{nothing:?}");
}

#[test]
fn paths_become_links_when_colour_is_on() {
    let workspace = Workspace::new(&[("a b%ş", "x\n")]);
    let root = workspace.path().canonicalize().unwrap();
    let linked = workspace.search(&["--hyperlink", "--color=always", "-l", "x"]).exact_text();
    let folder = if cfg!(windows) {
        let without_prefix = root.to_str().unwrap().trim_start_matches(r"\\?\").replace('\\', "/");
        format!("/{without_prefix}")
    } else {
        root.to_str().unwrap().to_owned()
    };
    let expected = format!("\x1b]8;;file://{folder}/a%20b%25%C5%9F\x1b\\");
    assert!(linked.starts_with(&expected), "{linked:?}");
    assert!(linked.ends_with("\x1b]8;;\x1b\\\n"), "{linked:?}");
    assert_eq!(workspace.search(&["--hyperlink", "-l", "x"]).text(), "a b%ş\n");
}

#[test]
fn heading_context_shows_where_a_match_is() {
    let code = "class A:\n    def f():\n        a\n        x1\n        b\n        x2\n    def g():\n        x3\n\nx4\n";
    let workspace = Workspace::new(&[("a.py", code)]);
    let result = workspace.search(&["--heading-context", "x", "a.py"]);
    let expected = "a.py=1=class A:\na.py=2=    def f():\na.py:4:        x1\na.py:6:        x2\n\
                    a.py=7=    def g():\na.py:8:        x3\na.py:10:x4\n";
    assert_eq!(result.text(), expected);

    let result = workspace.search(&["--heading-context", "-B1", "x[13]", "a.py"]);
    let expected = "a.py=1=class A:\na.py=2=    def f():\na.py-3-        a\na.py:4:        x1\n--\n\
                    a.py-7-    def g():\na.py:8:        x3\n";
    assert_eq!(result.text(), expected);

    let from_input = workspace.search_input(&["--heading-context", "x1", "-"], code.as_bytes());
    assert_eq!(from_input.text(), "<stdin>=1=class A:\n<stdin>=2=    def f():\n<stdin>:4:        x1\n");
}

#[test]
fn line_numbers_can_be_left_out() {
    let workspace = Workspace::new(&[("a.py", "def f():\n    a\n    x\n")]);
    let numbered = "a.py-2-    a\na.py:3:    x\n";
    let plain = "a.py-    a\na.py:    x\n";
    let cases = [
        (&["-n"][..], numbered),
        (&["--line-number"], numbered),
        (&["-N"], plain),
        (&["--no-line-number"], plain),
        (&["-n", "-N"], plain),
        (&["-N", "-n"], numbered),
    ];
    for (options, expected) in cases {
        assert_eq!(workspace.search(&[options, &["-B1", "x"]].concat()).text(), expected, "{options:?}");
    }
    assert_eq!(workspace.search(&["-N", "--column", "x"]).text(), "a.py:5:    x\n");
    assert_eq!(workspace.search(&["-N", "-o", "x"]).text(), "a.py:x\n");
    assert_eq!(workspace.search(&["-N", "--heading-context", "x"]).text(), "a.py=def f():\na.py:    x\n");
}
