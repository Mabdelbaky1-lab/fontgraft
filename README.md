<p align="center"><img src="page/sign.svg" width="64" alt=""></p>
<h1 align="center">Fontgraft</h1>
<p align="center"><b>Build your own coding font in the browser:</b><br>letters from one font, italic from another, icons, joined signs and Arabic.</p>
<p align="center"><b><a href="https://mabdelbaky1-lab.github.io/fontgraft/">Open Fontgraft</a></b> &nbsp;·&nbsp; <a href="README.ar.md">العربية</a></p>

<p align="center"><img src="docs/pictures/line-en.png" width="820" alt="One line of code in the finished font. Every sign has the colour of the font it comes from: the icon from Nerd Fonts, the letters from Fira Code, the joined signs from JetBrains Mono, the Arabic word from Plex Sans Arabic."></p>

You choose the parts and see them at once in a terminal and in an editor. Then you download four styles under a name of your own.

<p align="center"><img src="docs/film-en.gif" width="820" alt="Film, 19 seconds: a slider moves from the old font to the new one, the letters change with one click, a joined sign is switched off and on, Arabic comments stand in their cells, the font gets a name and is downloaded."></p>

- **See it first.** Your prompt and your code stand in the new font after every click. A slider compares it with the font you use now.
- **Your own fonts too.** Drop a .ttf, .otf or .woff file on the page, or the .zip as it came from its makers, unpacked or not.
- **Joined signs one by one.** Take `=>` from one font and switch `!=` off.
- **Arabic that keeps its columns.** Every letter fills one cell, and the letters still join.
- **It reads the licence.** If a font forbids changes, you learn it before the download, not after.
- **Nothing is uploaded.** The font is built on your computer. The first lines of [`page/index.html`](page/index.html) forbid every request to another address.

## What it cannot do

- Put Arabic in order. The font joins the letters, your program orders them. Windows Terminal, Ghostty and Zed do not do it yet (27 December 2026).
- Show joined signs in Alacritty or GNOME Terminal. They draw every sign alone.
- Give you the right to change a font that you bought. Its licence decides.

## Build it yourself

You need Rust, Node and Python 3. Nothing else is loaded.

```sh
rustup target add wasm32-unknown-unknown   # once: the part of Rust for the web
./build.sh     # makes dist/fontgraft.html, one file that opens with a double click
./check.sh     # all checks: words, licences, engine, finished fonts, the page in Chrome
```

The engine is also a program for the command line. Put the original fonts beside the `RECIPE.json` of a download, and it makes the same fonts, byte for byte. It reads .ttf and .otf files, no .woff yet:

```sh
cd engine && cargo build --release
target/release/fontgraft make RECIPE.json
```

How it works: [engine/ENGINE.md](engine/ENGINE.md).

## Licence

The program: [MIT](LICENSE). A font that you build keeps the licences of its parts; their texts are in the download. The fonts and icons inside keep their own licences: [THIRD-PARTY.md](THIRD-PARTY.md). Did you make one of these fonts, and something is not right? Please [write to us here](https://github.com/mabdelbaky1-lab/fontgraft/issues).

AI tools helped in the process.
