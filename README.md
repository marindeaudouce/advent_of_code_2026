# 🎄 Advent of Code 2026

Learning [Rust](https://www.rust-lang.org/) by solving [Advent of Code](https://adventofcode.com/) puzzles.

```
           ..--_
          /  | \| 
        _~^~^~_ *
    \) /  ^ ^  \ (/
      '_   -   _'
      / '-----' \
```

## Usage
Individual solutions live in the `./src/bin/` directory as separate binaries. Inputs and examples live in the the `./data` directory.

Run each days with `cargo run` followed by `--bin` to select the binary of the day. All days accept a command line argument: the file path.

```sh
cargo run --bin dayXX -- data/inputs/XX.txt
```