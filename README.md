# pnorm

Lexical path normalizer for webhook payload paths. Collapses `//`, removes `.` and `..`, reports traversal attempts without touching the filesystem.

## Quick start

```sh
cargo run -- ./a/../b//c
# b/c
```

Pipe one path per line:

```sh
cargo run -- --stdin <<'PATHS'
./inbox/../out
../../etc/passwd
PATHS
```

## Flags

| Flag | Meaning |
| --- | --- |
| `--json` | Print one JSON object per input path. |
| `--check` | Exit 3 if any input escapes its base. |
| `--stdin` | Read paths from stdin, one per line. |
| `-h`, `--help` | Show usage. |

Flags are positional-friendly: paths can come before or after flags. Empty stdin lines are skipped.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | All paths processed, no traversal under `--check`. |
| 2 | Bad flag, missing input, or stdin read error. |
| 3 | Traversal found while `--check` is active. |

## Examples

```sh
$ cargo run -- /srv/app/../../etc
/etc
$ cargo run -- --json ./a/../b//c
{"input":"./a/../b//c","normalized":"b/c","traversal":false}
$ cargo run -- --check ../secrets
../secrets
$ echo $?
3
```

Normalization is lexical. It does not resolve symlinks, check existence, or read metadata.

## Tests

```sh
cargo test
```
