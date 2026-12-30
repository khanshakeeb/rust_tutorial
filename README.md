# Rust Tutorial in Urdu/Hindi for Beginners

Sample code and slides for the Rust series on [Code with Shakeeb](https://www.youtube.com/@khanshakeeb).

## Episodes

| # | Topic | Video | Code | Slides |
|---|-------|-------|------|--------|
| 1 | Why Learn Rust? | [Watch](https://youtu.be/MG6bjQD3y0c) | [ep01-why-rust](ep01-why-rust) | [PDF](slides/Code%20With%20Shakeeb%20-%20YT%20V2.pdf) |
| 2 | Decisions, Loops and Functions | | [ep02-decisions-loops-functions](ep02-decisions-loops-functions) | [PDF](slides/ep02-decisions-loops-functions.pdf) |
| 3 | Ownership | | [ep03-ownership](ep03-ownership) | [PDF](slides/ep03-ownership.pdf) |

## Run the code

You need [Rust](https://www.rust-lang.org/tools/install) 1.85 or newer.

```sh
git clone https://github.com/khanshakeeb/rust_tutorial.git
cd rust_tutorial
cargo run -p ep01-why-rust
```

Each episode has its own folder. To run a different one, replace `ep01-why-rust` with that folder's name.

### Run other files

`cargo run -p ep01-why-rust` runs `src/main.rs` by default. Extra files, such as exercise solutions, are in the episode's `examples` folder. Run them with `--example` and the file name without `.rs`:

```sh
cargo run -p ep01-why-rust --example exercise
```

This runs `ep01-why-rust/examples/exercise.rs`. To list all the examples in an episode, leave out the name. Cargo shows an error, with the available examples below it:

```sh
cargo run -p ep01-why-rust --example
```
