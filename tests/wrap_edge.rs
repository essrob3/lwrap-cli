#[path = "../src/wrap.rs"]
mod wrap;

use wrap::{wrap_line, WrapOptions};

fn opts(width: usize) -> WrapOptions {
    WrapOptions {
        width,
        keep_indent: true,
    }
}

#[test]
fn width_of_one_places_each_word() {
    let lines = wrap_line("cron job", opts(1));
    assert_eq!(lines, vec!["cron", "job"]);
}

#[test]
fn indent_wider_than_width_still_emits_text() {
    let lines = wrap_line("        jobs", opts(4));
    assert_eq!(lines, vec!["        jobs"]);
}

#[test]
fn empty_line_stays_empty() {
    let lines = wrap_line("", opts(20));
    assert_eq!(lines, vec![""]);
}
