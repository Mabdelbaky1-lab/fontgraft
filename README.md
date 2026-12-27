<p align="center"><img src="page/sign.svg" width="72" alt=""></p>
<h1 align="center">Fontgraft</h1>
<p align="center">Build your own coding font in the browser: letters, icons, joined signs and Arabic, each from the font you like best.</p>
<p align="center"><b><a href="https://mabdelbaky1-lab.github.io/fontgraft/">Open Fontgraft</a></b> &nbsp; <a href="README.ar.md">العربية</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/computer-en-dark.png">
  <img src="docs/pictures/computer-en-light.png" alt="Left: choices for letters, icons, joined signs and Arabic. Right: a terminal and an editor in the finished font.">
</picture>

- **See it first.** Your prompt and your code, in the new font, at every click. Slide to compare it with the font you use now.
- **Four styles, one name.** The italic may come from another font.
- **Arabic that keeps its columns.** Every letter fills one cell, and the letters still join.
- **It reads the licence.** If a font forbids changes, you learn it before the download, not after.
- **Nothing is uploaded.** The page has no address to send to: see the first lines of [`page/index.html`](page/index.html).

## What it cannot do

- Put Arabic in order. The font joins the letters, your program orders them. Windows Terminal, Ghostty and Zed do not do it yet (27 December 2026).
- Show joined signs in Alacritty or GNOME Terminal. They draw every sign alone.
- Give you the right to change a paid font.

## Build it yourself

You need Rust, Node and Python 3. Nothing else is loaded.

```sh
./build.sh     # makes dist/index.html, one file that opens with a double click
./check.sh     # all checks: engine, finished fonts, the page in Chrome
```

The engine is also a program for the command line. Put the original fonts beside the `RECIPE.json` of a download, and it makes the same fonts, byte for byte:

```sh
cd engine && cargo build --release
target/release/fontgraft make RECIPE.json
```

How it works: [engine/ENGINE.md](engine/ENGINE.md).

## Licence

The program: [MIT](LICENSE). A font that you build keeps the licences of its parts; their texts are in the download. The fonts and icons inside keep their own licences: [THIRD-PARTY.md](THIRD-PARTY.md).

AI tools helped in the process.
