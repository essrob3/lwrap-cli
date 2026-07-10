#[path = "../src/wrap.rs"]
mod wrap;

use wrap::{wrap_text, WrapOptions};

fn opts(width: usize) -> WrapOptions {
    WrapOptions {
        width,
        keep_indent: true,
    }
}

#[test]
fn reflows_a_cron_note() {
    let text = "the nightly cron job rotates logs at 02:15 and then rebuilds the search index";
    let out = wrap_text(text, opts(36));
    assert_eq!(
        out.lines,
        vec![
            "the nightly cron job rotates logs at",
            "02:15 and then rebuilds the search",
            "index",
        ]
    );
}

#[test]
fn trailing_newline_is_normalized() {
    let out = wrap_text("one two\n", opts(40));
    assert_eq!(out.render(), "one two\n");
}

#[test]
fn crlf_input_is_accepted() {
    let out = wrap_text("alpha\r\nbeta\r\n", opts(40));
    assert_eq!(out.render(), "alpha\nbeta\n");
}

#[test]
fn indent_can_be_stripped() {
    let out = wrap_text(
        "    indented line\n",
        WrapOptions {
            width: 40,
            keep_indent: false,
        },
    );
    assert_eq!(out.render(), "indented line\n");
}
