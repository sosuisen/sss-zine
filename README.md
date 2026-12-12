# sss-zine

[日本語](README.ja.md)

sss-zine is a simple layout app for people who draw.
You use it to make the pages of a zine.

You put images and text on a base sheet to make one composition.
Then you export the composition as one PNG image.
A zine is a folder of these PNG images.

## Why

Illustrator is too much for this small job.
PowerPoint can do it, but it has too many features.
It also feels like making slides for work.
sss-zine does only one thing: it makes one composition at a time.

## Status

This project is in an early stage.
For now, the app can only make a base sheet of a given size.

## Planned features

![Story map of sss-zine](docs/sss-zine.png)

## What sss-zine does not do

- It does not do imposition. Use another tool for that.
- It does not export PDF files.
- It does not manage many pages or their order. One composition is one file.
- It does not edit images. You cannot draw on or crop them.

## Platforms

sss-zine will run on Windows.
Support for macOS and Linux will come later.
It will be released on GitHub Releases.

## Development

You need the Rust toolchain.

Build and run the app:

```
cargo run -p sss-zine
```

The repository has two Cargo workspaces.

- The root workspace holds the app.
  - `crates/sss-zine-core` is the model. It does not depend on the GUI library.
  - `crates/sss-zine` is the GUI. It uses [Freya](https://freyaui.dev/).
- The `tools` workspace holds the tools for development.

### Story map image

`docs/sss-zine.png` is made from `docs/storymap.md`.
After you change the story map, make the image again.
Run this command in the `tools` folder:

```
cargo run -p storymap-image
```

### Tests

```
cargo test --workspace
```

### Documentation lints

The lints of Clippy, rustc, and rustdoc check the doc comments.
Run both commands before you open a pull request:

```
cargo clippy --workspace --all-targets
cargo doc --no-deps --workspace
```

A public function that returns `Result` needs a `# Errors` section.
A public function that can panic needs a `# Panics` section.
A missing section is an error. The other lints give warnings.
Fix the warnings too.

The settings are in the `[workspace.lints]` tables of `Cargo.toml`.

Caution: the two lints for these sections check only public functions.
The lint for `# Panics` sees a panic only in the body of the function itself.
It does not see a panic in a function that the body calls.
Write the `# Panics` section by hand in that case.

No lint checks these rules. Follow them by hand.

- The summary of a function that returns a value starts with "Returns the".
  A function that makes a value of its own type starts with a verb such as "Makes".
- Doc comments have no `# Examples` section.
- A private item has no doc comment (`///` or `//!`).
- The code has no comment that gives a reason or a caution, and no comment that says what the code does.
  A reason goes to a GitHub issue or an ADR.
  The Japanese line above each test stays: it is the specification of the test.
  The `//!` comment at the top of a crate stays. This includes `main.rs` and the test crates.

### Coverage and mutation testing

[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) measures the coverage.
[cargo-mutants](https://mutants.rs/) runs the mutation tests.
Install the tools once:

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
cargo install cargo-mutants --locked
```

Measure the coverage:

```
cargo cov            # a table per file
cargo cov --html     # a report per line in target/llvm-cov/html/index.html
```

`cargo cov` fails when the line coverage is below 90%.
The settings are in `.cargo/config.toml`.

Run the mutation tests before you open a pull request:

```
cargo mutants
```

The settings are in `.cargo/mutants.toml`.

This file is left out of the coverage and the mutation tests.
An ordinary test cannot run it.

- `crates/sss-zine/src/main.rs`: the entry point. It opens the window.

## License

[MIT](LICENSE)
