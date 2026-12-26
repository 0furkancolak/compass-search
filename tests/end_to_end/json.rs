//! `--json` output, in the format of `rg --json`.

use crate::support::Workspace;

#[test]
fn prints_one_message_per_line() {
    let workspace = Workspace::new(&[("a", "one\nfoo \"q\" foo\n")]);
    let expected = concat!(
        r#"{"type":"begin","data":{"path":{"text":"a"}}}"#,
        "\n",
        r#"{"type":"context","data":{"path":{"text":"a"},"lines":{"text":"one\n"},"line_number":1,"absolute_offset":0,"submatches":[]}}"#,
        "\n",
        r#"{"type":"match","data":{"path":{"text":"a"},"lines":{"text":"foo \"q\" foo\n"},"line_number":2,"absolute_offset":4,"submatches":[{"match":{"text":"foo"},"start":0,"end":3},{"match":{"text":"foo"},"start":8,"end":11}]}}"#,
        "\n",
        r#"{"type":"end","data":{"path":{"text":"a"},"binary_offset":null}}"#,
        "\n",
    );
    assert_eq!(workspace.search(&["--json", "-B1", "--color=always", "foo"]).exact_text(), expected);
}

#[test]
fn invalid_utf8_is_encoded_as_base64() {
    let workspace = Workspace::new(&[]);
    workspace.write("a", b"a foo\xff\n");
    let text = workspace.search(&["--json", "foo"]).text();
    assert!(text.contains(r#""lines":{"bytes":"YSBmb2//Cg=="}"#), "{text}");
}

#[test]
fn prints_nothing_without_a_match() {
    let result = Workspace::new(&[("a", "x")]).search(&["--json", "y"]);
    assert_eq!((result.code, result.text()), (Some(1), String::new()));
}
