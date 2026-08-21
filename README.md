# rlp-encoder

A small RLP encoder for the command line. It reads one expression per line,
encodes it with the Recursive Length Prefix rules, and prints lowercase hex.

## Quick start

```sh
cargo run --quiet -- 0x01,0x02,0x03
```

```
c3010203
```

Expressions mix hex byte strings and bracketed lists:

```sh
printf '[0x01,0x02],0x03\n0x80\n' | cargo run --quiet --
```

```
c4c2010203
8180
```

A single top-level item is encoded on its own; two or more top-level items are
wrapped in a list. Empty input lines are skipped.

## Flags

| Flag | Argument | Default | Meaning |
| --- | --- | --- | --- |
| `-f`, `--file` | path | stdin | Read expressions from a file |
| `-p`, `--prefix` | none | off | Print `0x` before each hex result |
| `-q`, `--quiet` | none | off | Parse and validate without printing |
| `-h`, `--help` | none | off | Show usage and exit |

Inline arguments win over `--file`. Several inline arguments are joined with
commas, so `rlpenc 0x01 0x02` behaves like `rlpenc 0x01,0x02`.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | every line encoded |
| 1 | usage or I/O failure (missing file, unknown flag) |
| 2 | at least one line failed to parse |

Parse failures are reported on stderr with the line number, and the remaining
lines are still processed.

## Input format

- `0x` followed by an even number of hex digits is one byte string.
- Bare hex digits (`01`, `deadbeef`) are accepted as well.
- `[` and `]` group items into a nested list; commas and spaces separate items.
- Empty lines are skipped, and `[]` encodes the empty list.

## Tests

```sh
cargo test
cargo check --all-targets
```

Unit tests live next to the encoder and parser modules and cover the 55/56 byte
prefix boundary, nested lists, and malformed input.
