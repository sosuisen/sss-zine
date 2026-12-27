# Building sss-zine

This file is for people who build and change sss-zine.

You can build the app on Windows, on macOS and on Linux.

You need the Rust toolchain.
On Windows, you also need the Windows SDK. The build uses its resource compiler `rc.exe` to put the icon into the exe file.
On macOS, you also need the Xcode Command Line Tools (`xcode-select --install`).
On Linux, you also need a C compiler and the development files of these libraries, because the prebuilt Skia links to them.
On Ubuntu, install them with this command:

```
sudo apt install build-essential libfontconfig1-dev libfreetype-dev libegl-dev libgl-dev libgles-dev libwayland-dev
```

The screen of the app is in Japanese, and the tests measure Japanese text.
So the tests also need a Japanese font, such as `fonts-noto-cjk` on Ubuntu.

The build was checked on Ubuntu 26.04 and on the `ubuntu-latest` runner of GitHub Actions.

Build and run the app:

```
cargo run -p sss-zine
```

The repository has two Cargo workspaces.

- The root workspace holds the app and the crates of the drawing function API.
  - `crates/sss-zine-document` has the base sheet, the objects, and the content of a save file. It does not depend on the GUI library, and it does not touch files.
  - `crates/sss-zine-render` draws the base sheet and the objects on a Skia canvas. The screen, the PNG export and the PDF export use it. It depends on Skia, but not on the GUI library. Another app can depend on it by path and call `render_png` or `render_pdf`. These functions read a `.zine` file and return its sheet as a PNG or as a PDF of one page.
  - `crates/sss-zine-core` is the model. It holds the sheet of `sss-zine-document`. It does not depend on the GUI library, and it does not touch files.
  - `crates/sss-zine-infra` reads and writes files for the model.
  - `crates/sss-zine-dispatcher` hands the events to the model. It hands the file effects of the model to `sss-zine-infra`. It gives the screen effects back to the GUI.
  - `crates/sss-zine-ui` is the GUI. It uses [Freya](https://freyaui.dev/).
  - `crates/sss-zine` is the entry point. It builds the parts above and opens the window. On macOS, it makes the menu bar of the OS with [muda](https://github.com/tauri-apps/muda).
  - `drawing-function/drawing-function-api` holds the types and the checks of the drawing function API. A drawing function is a plugin that draws a shape.
  - `drawing-function/drawing-function-host` loads and runs the plugins.
  - `drawing-function/drawing-function-sdk` is what the author of a plugin writes against. Its tests build a sample plugin for the `wasm32-unknown-unknown` target. `rust-toolchain.toml` names the target, so rustup installs it.
  - `drawing-function/drawing-function-build` builds a plugin, checks the built file in the host, and writes it out. The tests of the SDK build their sample plugin with it.
  - `drawing-function/drawing-function-preview` is the preview window that the template of a plugin opens. `cargo run -p drawing-function-preview --example sample` opens it with the sample drawing function of its tests.
  - `drawing-function/drawing-function-bundle` checks the default drawing functions of a release in the host and lays out the files of `drawing-functions.zip`. See "Default drawing functions" below.
  - `drawing-function/color-picker` is the color panel of the color fields. Both the app and the preview use it. It lives under `drawing-function/` because the preview depends on it.
  - `drawing-function/drawing-function-sdk-macros` holds the derive macros of the SDK. The author uses them through the SDK. Its tests compile small crates with [trybuild](https://github.com/dtolnay/trybuild). Each crate in `tests/pass/` must compile and run. Each crate in `tests/compile_fail/` must not compile, and the error of the compiler, with the place it points at, must be the same as the `.stderr` file next to it. A new Rust version can change how the compiler writes the errors. After you change the version in `rust-toolchain.toml`, run `TRYBUILD=overwrite cargo test -p drawing-function-sdk-macros`, and read the changes of the `.stderr` files before you commit them.
  - The crates under `drawing-function/` do not depend on the crates under `crates/`.
- The `tools` workspace holds the tools for development.

## The prebuilt Skia

The app writes PDF files with the `pdf` feature of Skia (ADR 025).
The prebuilt Skia files of Freya do not have this feature.
So the build takes the prebuilt Skia from the Releases of [sosuisen/skia-binaries](https://github.com/sosuisen/skia-binaries).
`SKIA_BINARIES_URL` in `.cargo/config.toml` holds the address.

That repository has files for four targets: Windows on x64, Windows on ARM64, macOS on Apple silicon and Linux on x64.
Its README lists the sets of features that it has for each target.
On another target, or with another set of features, the build finds no file and compiles Skia from its source. That needs LLVM, Ninja and Python.
On Windows on ARM64, that build stops. See "Windows on ARM64" below.

A variable `SKIA_BINARIES_URL` of your shell wins over the one in `.cargo/config.toml`.

Cargo reads `.cargo/config.toml` only when you run it in this repository.
An app in another folder that depends on `crates/sss-zine-render` must set `SKIA_BINARIES_URL` itself, to the same address.

A git worktree under this folder also reads the `.cargo/config.toml` of this folder.
So a worktree of a branch from before this change asks this address for files that it may not have. Rebase such a branch.

Change the version of `freya-skia-safe` in these steps:

1. In sosuisen/skia-binaries, run the `build` workflow with the new version. Wait until the Release of that version has all its files.
2. Change the version of `freya-skia-safe` in the `Cargo.toml` files.
3. Change the version in `SKIA_BINARIES_URL` in `.cargo/config.toml`.

If you skip step 1 or step 3, the build finds no file and compiles Skia from its source. In the CI, that is slow and may fail.

## Windows on ARM64

A native build takes the prebuilt Skia like the other targets. It needs no LLVM, Ninja or Python.
The CI has no job for this target.

A plain `cargo build` cannot compile Skia from its source on this target.
Ninja reaches the Skia headers in the Cargo registry by a path that starts in the target folder.
Some of these joined paths are longer than 260 characters, and ninja stops with "The filename or extension is too long".
So when the version of `freya-skia-safe` changes, the Release of sosuisen/skia-binaries must have the files for Windows on ARM64 too.

When the Release has no file for your build, build for x64 instead. An x64 exe also runs on Windows on ARM64:

```
cargo +1.100.1-x86_64-pc-windows-msvc run -p sss-zine
```

## App icon

`images/icon.ico` is the icon of the app on Windows.
The build puts it into the exe file.
The window reads its icon from the exe file.
To change the icon, replace `images/icon.ico` and build again.
`images/icon.png` is the picture that the icon was made from.
`images/icon.clip` is the source file of the picture.
`images/icon.icns` is the icon for macOS.
Only the app bundle below uses it.
With `cargo run`, the Dock shows the generic icon of a Unix executable.
The app does not set the icon in the Dock from code, because macOS does not put such an icon in its rounded frame.
To change the icon, replace `images/icon.icns` and make the bundle again.
On macOS, the window has no icon of its own.

To make the app bundle for macOS, run this on macOS:

```
scripts/bundle-macos.sh
```

It builds the app in release mode and makes `target/release/sss-zine.app`.
If `CARGO_TARGET_DIR` is set, the bundle goes into its `release` folder instead.
The bundle has `Contents/MacOS/sss-zine`, `Contents/Resources/icon.icns`, and `Contents/Info.plist`.
`Info.plist` points to the icon, so Finder and the Dock show it in the rounded frame of macOS.
The version in `Info.plist` comes from the version of the crate `sss-zine`.
The bundle is not signed.
`scripts/package-macos.sh` makes the package of a release from this bundle. See "Packages" below.

## Packages

A release gives one package for each OS to the artists.
Each package has a script that makes it. Run the script on its own OS.

| OS | Script | Package |
|---|---|---|
| Windows | `scripts\package-windows.ps1` | `target\release\sss-zine-<version>-windows-x64.msi`, an installer |
| macOS | `scripts/package-macos.sh` | `target/release/sss-zine-<version>-macos-arm64.zip`, a zip file that holds `sss-zine.app` |
| Linux | `scripts/package-linux.sh` | `target/debian/sss-zine_<version>-1_amd64.deb`, a package for Debian and Ubuntu |

A release also gives `drawing-functions.zip`, the zip file of the default drawing functions.
`scripts/package-drawing-functions.sh` makes it in `target/release`. See "Default drawing functions" below.

Each script of an OS builds the app in release mode first.
The version in the names comes from the version of the crate `sss-zine`.
On a Mac with an Intel CPU, the name of the zip file ends with `x86_64`.
The packages are not signed with a certificate.

### Windows

The script needs the [WiX Toolset 3](https://github.com/wixtoolset/wix3/releases).
Put the folder of `candle.exe` and `light.exe` on the `PATH`.
`packaging/windows/sss-zine.wxs` tells what the installer does.
The installer puts `sss-zine.exe` and the license into `C:\Program Files\sss-zine`, and it adds sss-zine to the Start menu.
It asks for the rights of an administrator.
A newer installer replaces an older sss-zine.

Caution: never change `UpgradeCode` in `sss-zine.wxs`.
Windows uses it to find the older sss-zine.

The script builds the app with the C runtime inside the exe file (`crt-static`).
So the app starts on a PC that has no Visual C++ Redistributable.
A normal build needs the DLLs of that runtime.
The script fails if the exe file still asks for them.

### macOS

The script makes the app bundle with `scripts/bundle-macos.sh`.
Then it gives the bundle an ad-hoc signature and puts it into a zip file.
An ad-hoc signature is not a certificate, and Apple has not notarized the app.
So macOS does not open the app the first time, and shows a warning.
The artist then allows the app with "Open Anyway" in System Settings, under Privacy & Security.

### Linux

The script needs [cargo-deb](https://github.com/kornelski/cargo-deb):

```
cargo install cargo-deb --locked
```

The table `[package.metadata.deb]` in `crates/sss-zine/Cargo.toml` tells what goes into the package.
The package puts the app into `/usr/bin/sss-zine`.
It also puts `packaging/linux/sss-zine.desktop` and `images/icon.png` into the system, so the desktop shows sss-zine in its list of apps.
cargo-deb finds the libraries that the app needs and writes them into the package.
So the package needs the Ubuntu version that built it, or a newer one.

### Default drawing functions

`default-drawing-functions.json` lists the plugins of the zip file. Each entry has these items:

| Item | Meaning |
|---|---|
| `repository` | The repository of the plugin on GitHub: `<owner>/<name>` |
| `plugin_version` | The plugin version. The plugin file comes from the Release `v<plugin version>` of the repository |
| `folder` | The folder of the plugin file in the zip file, such as `shapes/stars`. Leave it out to put the file at the top |

`scripts/package-drawing-functions.sh` needs the [GitHub CLI](https://cli.github.com/) and `zip`. It does these steps:

1. It removes the zip file of an earlier run.
   Then it takes the `.wasm` file of each Release, and the `LICENSE` file of the repository at the tag of the Release.
   It tries a download 5 times, because a push to a plugin repository deletes its Release and makes it again.
2. It checks each plugin with the crate `drawing-function-bundle`.
   The host must load the plugin. The `usage` of the plugin must give the plugin version of the list.
   The namespace of the plugin must be the owner of the repository, in lower case.
3. It puts each plugin file into its folder, and each license into `LICENSES/<namespace>.<name>-LICENSE`.
   Two plugin files whose names differ at most in case are refused, also in two folders.

When a step fails, the script makes no zip file.
To add a plugin or to take a newer plugin version, change the list.

A plugin version names a Release, not a commit.
A push to a plugin repository makes the Release of the same plugin version again.
So a later release of sss-zine can hold another plugin file, although the list did not change.

## Release

The version of a release comes only from its Git tag.
`Cargo.toml` keeps the placeholder version `0.0.0`. Do not change it for a release.

To make a release, put a tag on a commit of `main` and push the tag:

```
git switch main
git pull
git tag v1.2.3
git push origin v1.2.3
```

The push starts the workflow `.github/workflows/release.yml`. It does these steps:

1. It reads the version from the tag and writes it into `Cargo.toml` on the runner (`scripts/set-version.sh`).
2. It runs the tests again on Windows, macOS and Linux, at the commit of the tag.
3. It builds the three packages with the scripts above.
4. It checks each package. It installs the MSI file and the deb file on the runner, and it unpacks the zip file.
5. It builds `drawing-functions.zip` with `scripts/package-drawing-functions.sh`.
6. It makes a GitHub Release with the name of the tag and adds the three packages and `drawing-functions.zip` to it.

When a step fails, the workflow makes no Release.
Fix the problem on `main`, and push a tag with a new version.

The tag must have the form `v1.2.3`: a `v` and three numbers.
The first two numbers are at most 255, and the third is at most 65535. An MSI file cannot keep larger numbers.
A tag with a suffix, such as `v1.2.3-rc.1`, is refused.

The runner for Linux is `ubuntu-latest`, so the deb file needs that Ubuntu version or a newer one.
The runner for macOS has an Apple CPU, so the zip file is for a Mac with an Apple CPU.

A pull request that changes a file of the packages also starts the workflow.
These files are the workflow, the files in `scripts/`, `packaging/` and `images/`, the two `Cargo.toml` files of the app, `.gitattributes`, `default-drawing-functions.json`, and the files of the crates `drawing-function-bundle`, `drawing-function-host` and `drawing-function-api`.
This is a trial: it builds and checks the packages with the version `0.0.1`, builds `drawing-functions.zip`, and makes no Release.
The packages of a trial are in the artifacts of the run.

## Story map image

`docs/sss-zine.png` is made from `docs/storymap.md`.
After you change the story map, make the image again.
Run this command in the `tools` folder:

```
cargo run -p storymap-image
```

## Tests

```
cargo test --workspace --no-fail-fast
```

The tests of `crates/sss-zine-ui` count how many times the screens read the SVG of a drawing object and draws its bitmap.
The counts are in `sss-zine-render`, behind its `testing` feature. The `testing` feature of `sss-zine-ui` turns it on.
`sss-zine-ui` names itself as a dev-dependency with this feature, so `cargo test` and `cargo cov` turn it on without an argument.
A build of the app, such as `cargo build -p sss-zine` or `cargo build --workspace`, does not turn it on.
A command that builds the tests, such as `cargo clippy --workspace --all-targets`, turns it on.
So the CI runs Clippy a second time without `--all-targets`, to check the code as the app builds it.

### Measuring the export and the zoom

Some ignored tests measure the time and the memory of the PNG export and of one zoom step (#93, #268).
They print tables in Markdown, and check nothing.
Run them in a release build, one test at a time, on Linux:

```
cargo test -p sss-zine-render --release --test it measuring:: -- --ignored --nocapture --test-threads=1
cargo test -p sss-zine-ui --release --test it measuring:: -- --ignored --nocapture --test-threads=1
```

The memory is the peak of the resident memory of the test process during a step, above the memory it had before the step.
The tests read it from `/proc/self/status`, so on another OS the memory column shows `-`.
A large sheet needs much memory: run a test under a memory cap, such as `systemd-run --user --scope -q -p MemoryMax=8G -p MemorySwapMax=0 -p OOMPolicy=continue cargo test ...`.
The zoom tests draw the screen with the CPU, as freya-testing does, so their times differ from those of the app, which draws with the GPU.

## Formatting

rustfmt formats the code.
Run it after each edit:

```
cargo fmt --all
```

Check the format before you open a pull request:

```
cargo fmt --all --check
```

## Documentation lints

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

Clippy also warns about a function that is longer than 100 lines.
The setting is `too_many_lines` in the `[workspace.lints.clippy]` table of `Cargo.toml`.

Clippy and rustc also give the warnings that are on by default.
Fix them too.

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

## Rust version

`rust-toolchain.toml` names the Rust version of this workspace.
rustup installs that version the first time you run a `cargo` command here.
The CI uses the same file.
To move to a new version, change the number in a pull request.
The `tools` workspace uses the same version, but the CI does not check it. Build the tools by hand after you change the version.

## CI

GitHub Actions runs the checks for every pull request and for every push to `main`.
The workflow is `.github/workflows/ci.yml`.
The jobs `windows` and `linux` run these commands on Windows and on Linux:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace -- -D warnings
cargo doc --no-deps --workspace
cargo cov --summary-only
```

The job `macos` runs Clippy and the tests on macOS:

```
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace -- -D warnings
cargo test --workspace --no-fail-fast
```

Before the commands, the job `linux` installs the libraries and the Japanese font listed at the top of this file, except `build-essential`. The runner already has a C compiler.

The job `ci` passes only when the jobs `changes`, `windows`, `macos` and `linux` all pass.
The ruleset of `main` requires the job `ci`. So a pull request needs Windows, macOS and Linux.
Before a pull request, run the checks that your own machine can run.
The CI runs the checks on Windows, macOS and Linux.

A warning from Clippy or rustdoc fails the CI.
The CI does not run the mutation tests. Run them on your machine before a pull request.
The CI does not check the `tools` workspace.

When a change touches only `docs/`, Markdown files, `LICENSE` or `tools/`, the CI skips the commands and passes.

## Coverage and mutation testing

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

Before you open a pull request, run the mutation tests on the code that the branch changed:

```
git diff origin/main...HEAD > changes.diff
cargo mutants --in-diff changes.diff --list | wc -l
cargo mutants --in-diff changes.diff -f crates/sss-zine-core/src/model.rs
```

Count the mutants with `--list` first.
Keep each run to 20 mutants or fewer.
Narrow a run with `-f` (a file) and `-F` (a regular expression on the mutant's name, such as a function name).
A short run ends before Claude Code moves a command to the background.
A command in the background can be stopped when memory runs low, and then its results are lost.

When a mutant is missed, make a test stronger or remove the code.
Some missed mutants can stay: a change that gives the same result, a layout value, or a call into a file that the tests leave out.
Write each of them and the reason in the pull request.

Run the whole set now and then, for example after a large change:

```
cargo mutants
```

The settings are in `.cargo/mutants.toml`.
The output goes to `mutants.out/`, which Git ignores.

These files are left out of the coverage and the mutation tests.
An ordinary test cannot run them.

- `crates/sss-zine/src/main.rs`: the entry point. It builds the file access, the store that keeps the model, and the dispatcher, and opens the window.
- `crates/sss-zine-ui/src/os_dialog.rs`: the "save as" dialogs and the "open" dialog of the OS. They wait for the artist to answer.
- `crates/sss-zine/src/mac_menu.rs`: the menu bar of macOS, which the OS shows and the artist chooses from. The developer agreed to leave it out on 2026-12-14 (#181).
- `crates/sss-zine-infra/src/file_manager.rs`: it starts the file manager of the OS, which opens a window. The tests give the file access their own function that opens a folder. The developer agreed to leave it out on 2026-12-16 (#294).
- `drawing-function/color-picker/src/window_cursor.rs`: it hands a cursor with a picture of its own to the real window. The developer agreed to leave it out on 2026-12-24 (#571).
