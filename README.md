# csv-peek

A small Rust CLI that profiles a CSV stream without loading the whole file into
memory. It reports row count, missing values, and simple per-column type counts.

```powershell
cargo run -- data.csv
Get-Content data.csv | cargo run -- -
```

The first row is treated as the header. Blank and whitespace-only cells count
as missing; other cells are classified as boolean, integer, number, or text.
This is a quick profile, not a schema validator.

Run checks with `cargo fmt --all -- --check`, `cargo test`, and
`cargo clippy --all-targets -- -D warnings`.
