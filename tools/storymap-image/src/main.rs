//! Renders the story map of sss-zine as a PNG image.
//!
//! Run it in the `tools` folder: `cargo run -p storymap-image`.

use std::path::Path;

use storymap::image::{ImageOptions, render_png};

const OUTLINE: &str = "docs/storymap.md";
const IMAGE: &str = "docs/sss-zine.png";

fn main() {
    // The manifest is in `tools/storymap-image`, two levels below the repository.
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let outline = std::fs::read_to_string(repository.join(OUTLINE))
        .unwrap_or_else(|error| panic!("cannot read {OUTLINE}: {error}"));
    let map = storymap::parse(&outline);
    let options = ImageOptions {
        scale: 2.0,
        ..ImageOptions::default()
    };
    std::fs::write(repository.join(IMAGE), render_png(&map, &options))
        .unwrap_or_else(|error| panic!("cannot write {IMAGE}: {error}"));
    println!("wrote {IMAGE}");
}
