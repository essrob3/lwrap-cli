# lwrap-cli

Wraps fixed-width text without splitting words. Reads a file or standard
input and reflows each line to the requested column count.

```
$ cat notes.txt
the nightly cron job rotates logs at 02:15 and then rebuilds the search index
$ lwrap notes.txt --width 36
the nightly cron job rotates logs at
02:15 and then rebuilds the search
index
```

## How it works

Each input line is wrapped on its own. Words are packed greedily until the
next word would cross the width limit, then a new line starts. Explicit
newlines are preserved, and leading indentation is carried into every
wrapped line so lists and quoted blocks keep their shape.

Words longer than the available width are never split. They are emitted on
a line of their own and simply overflow the limit.

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--width N` | `72` | Column limit for wrapped output. |
| `--no-keep-indent` | off | Strip leading whitespace before wrapping. |
| `--check` | off | Print nothing; exit 1 if a line exceeds the limit. |
| `-h`, `--help` | | Print usage. |

Pass `-` or no path at all to read from stdin.

## Output and exit codes

Wrapped text goes to stdout with a trailing newline. Diagnostics go to
stderr.

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | I/O error, or `--check` found an over-long line. |
| `2` | Invalid arguments, such as `--width 0`. |

## Project layout

```
src/main.rs   argument parsing and I/O
src/wrap.rs   wrapping primitives and unit tests
tests/        integration tests over the wrapping API
```

## Development and tests

```
cargo test
cargo run -- notes.txt --width 40
```

## Limitations

Tabs count as a single column and the wrapper assumes a monospaced font.
It does not hyphenate or justify text.

## License

MIT. See LICENSE.
