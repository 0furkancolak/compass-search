use super::*;

fn words(editor: &str, path: &str) -> String {
    let (program, arguments) = command_line(editor, Path::new(path), 7);
    let arguments: Vec<_> = arguments.iter().map(|argument| argument.to_str().unwrap()).collect();
    let words = format!("{program} {}", arguments.join(" "));
    if cfg!(windows) { words.replace('\\', "/") } else { words }
}

#[test]
fn each_editor_is_told_the_line_in_its_own_way() {
    assert_eq!(words("vi", "a.rs"), "vi +7 ./a.rs");
    let absolute = if cfg!(windows) { "C:/a.rs" } else { "/a.rs" };
    assert_eq!(
        words("/usr/bin/emacsclient -nw", absolute),
        format!("/usr/bin/emacsclient -nw +7 {absolute}")
    );
    assert_eq!(words("code --wait", "a.rs"), "code --wait --goto ./a.rs:7");
    assert_eq!(words("/opt/hx", "a.rs"), "/opt/hx ./a.rs:7");
    assert_eq!(words("C:/bin/hx.exe", "a.rs"), "C:/bin/hx.exe ./a.rs:7");
    assert_eq!(words("notepad", "a.rs"), "notepad ./a.rs");
}

#[test]
fn a_path_never_looks_like_an_option() {
    assert_eq!(words("vim", "-c quit"), "vim +7 ./-c quit");
    assert_eq!(words("vim", "+q"), "vim +7 ./+q");
}
