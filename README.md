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
There is no working app yet.

## Planned features

- Make a base sheet and set its size.
- Show the whole base sheet at a zoom level that fits the window.
- Drag and drop PNG and JPEG files onto the base sheet.
- Add text to the base sheet.
- See and change the order of objects in the object panel.
- Move objects by dragging.
- Save a composition in the sss-zine format.
- Export a composition as a PNG image.

Later, you will be able to set the background color.
You will also be able to zoom in and out.
You will also be able to resize objects and change the font, font size, and text color.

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

## License

[MIT](LICENSE)

## Documents

The design documents are in Japanese.

- [Story map](docs/storymap.md)

## Story map

![Story map of sss-zine](docs/sss-zine.png)
