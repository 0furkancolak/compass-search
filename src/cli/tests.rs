use super::*;

fn parse(arguments: &[&str]) -> Args {
    Args::try_parse_from([&["compass-search"], arguments].concat()).unwrap().with_pattern().unwrap()
}

#[test]
fn color_follows_the_destination_unless_forced() {
    let auto = parse(&["x"]);
    assert_eq!(auto.color(Destination::ColorTerminal), Color::On);
    assert_eq!(auto.color(Destination::PlainTerminal), Color::Off);
    assert_eq!(auto.color(Destination::PipeOrFile), Color::Off);

    assert_eq!(parse(&["x", "--color=always"]).color(Destination::PipeOrFile), Color::On);
    assert_eq!(parse(&["x", "--color=never"]).color(Destination::ColorTerminal), Color::Off);
}

#[test]
fn long_lines_are_shortened_only_on_a_terminal_by_default() {
    let default = parse(&["x"]);
    assert_eq!(default.line_limit(Destination::PipeOrFile), None);
    assert_eq!(default.line_limit(Destination::PlainTerminal), Some(TERMINAL_MAX_COLUMNS));

    assert_eq!(parse(&["x", "--max-columns=0"]).line_limit(Destination::ColorTerminal), None);
    assert_eq!(parse(&["x", "--max-columns=50"]).line_limit(Destination::PipeOrFile), Some(50));
}

#[test]
fn specific_context_options_override_the_general_one() {
    assert_eq!(parse(&["x", "-C2", "-A5"]).context(), Context { before: 2, after: 5 });
    assert_eq!(parse(&["x", "-B1"]).context(), Context { before: 1, after: 0 });
}

#[test]
fn rejects_contradictory_or_out_of_range_options() {
    for arguments in [&["x", "-c", "-l"][..], &["x", "-j0"], &["x", "-j257"], &["x", "-C", "-1"], &[]] {
        assert!(Args::try_parse_from([&["compass-search"], arguments].concat()).is_err(), "{arguments:?}");
    }
}

#[test]
fn first_argument_is_a_pattern_or_a_path() {
    let positional = parse(&["x", "a", "b"]);
    assert_eq!(positional.patterns, ["x"]);
    assert_eq!(positional.paths, [PathBuf::from("a"), PathBuf::from("b")]);

    let named = parse(&["a", "b", "-e", "x", "-e", "-y"]);
    assert_eq!(named.patterns, ["x", "-y"]);
    assert_eq!(named.paths, [PathBuf::from("a"), PathBuf::from("b")]);
}
