<h1><img src="images/icon.png" alt="" width="48" height="48" align="absmiddle"> sss-zine</h1>

[日本語](README.ja.md)

sss-zine is a simple layout tool for people who draw.

- You can put images, text, and shapes on a base sheet to make one composition.
- You can export the composition as one PNG image, or as a PDF of one page.
- You can make shapes with drawing functions.

I like to put geometric artwork in my compositions.
That is why you can freely add your own drawing functions to the tool. You can make a drawing function from [this template](https://github.com/sosuisen/drawing-function-template/).

A drawing function is a program. It takes values such as a radius, an angle, and a number of repeats, and it draws a shape from them.
Since the 1960s, people have used this way of making shapes from parameters to make works with computer graphics.
I think sss-zine is a small part of that tradition.

I made it mainly to make the pages of a zine, a small booklet that a person makes on their own.
I think it is also useful for layout work in general.

<a href="images/sss-zine_en.png"><img src="images/sss-zine_en.png" alt="A page made with sss-zine" width="360"></a>

## Default drawing functions

A new sss-zine has no drawing function. Each release has the file `drawing-functions.zip` with the default ones.

1. Download `drawing-functions.zip` from the [Releases](https://github.com/sosuisen/sss-zine/releases).
2. In sss-zine, open "App settings..." and press "Open the drawing functions folder". The folder is `.sss-zine/drawing-functions` in your home folder.
3. Unpack the zip file into this folder.
4. Start sss-zine again.

The folder `LICENSES` of the zip file holds the license of each drawing function. sss-zine does not read it.

## What sss-zine does not do

- It does not export a PDF of many pages. It does not do imposition. It does not manage many pages or their order.
  - Another tool, [sss-fold](https://github.com/sosuisen/sss-fold), can do these.
- It does not edit images. You cannot draw on images or crop them.

## Platforms

- Windows
- macOS
- Linux

## Development

See [BUILD.md](BUILD.md) for how to build, test, and check the code.

## License

[MIT](LICENSE)
