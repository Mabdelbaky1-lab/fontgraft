# The engine

How the engine works, and the contract between it and the page (chapter 3). 28 December 2026. **M** = measured or tested. **R** = read. **C** = a conclusion, not tested.

## 1. State

| Part | State |
|---|---|
| Read TTF, OTF (CFF), collections, variable TTF, damaged files | done |
| Letters, icons, other signs, joined signs, Arabic, zero, built-in choices | done |
| Joined signs, lines, blocks, Braille, edges of a prompt drawn by the engine itself | done, new: no licence of others needed |
| Four styles, names, licences, .zip, recipe | done |
| Command line, web module, worker | done, see 6 |
| WOFF, WOFF2, CFF2 (variable OTF), color glyphs | version 1.1, see 8 |

`core` 6,000 lines Rust without any dependency, without `unsafe`, without the standard library: it cannot open a file or a connection. `cli` and `web` are thin.

```
./check.sh rust                                   # the tests
./check.sh families                               # builds nine families and lets three judges look at them
cd engine; cargo build --release --offline        # target/release/fontgraft
target/release/fontgraft make families/full.json OUT
```

## 2. Rules

**Output** is always TrueType (.ttf). OTF letters become curves of that kind, at most 0.04 % of the em away. The letters of the first font stay byte for byte, with their hints, as long as nothing about them changes. Hints get lost with OTF, a variable font away from its default, a made bold or italic, or another cell; the note says so.

**The licence reader** (`core/src/licence.rs`) says "allowed" only with a proof and with nothing against it. No list of forbidding words is ever complete. So in the licence field of a free font every sentence has to consist of words that such notices always use; one unknown sentence, in any language, makes the answer "not clear", and the page shows this sentence. Whole licence texts, the lines of the owner and the description are free text: they are read with lists of words, also in other languages. A "no" to changes in Arabic is a "no".

**Cell and line.** The regular style decides: width of the cell, line, size of the Arabic, which letters get two cells. All other styles follow, also from another font with other units (size = target cell / own cell). One line height is written into all three places that programs read (hhea, typo, win). Choice between them: as the known icon patcher does it.

**Fixed width.** Every width is 0 or whole cells. Set: `isFixedPitch`, PANOSE 9, average width = cell. A sign of the first font with another width is put into the middle of its cells.

**Icons** (`icons`: `mono` or `normal`): the sizes, places and groups of the known icon patcher (`core/src/icons.rs`). `mono` stays in one cell; `normal` may hang over into the next. Groups of Octicons and Weather are not in it: their final numbers cannot be told from the table.

**Joined signs from a font.** `calt`, `liga`, `clig`, `rclt` with everything that they call, in their order. Characters get the glyph of the new letters; only what the rules produce is copied. Size = cell / cell; moved so that the bars of `=` are at the same height. Rules that change letters or digits (`www`, `fi`, `0x`) stay behind and are counted. After the mix the engine reads its own font again and compares about 150 rows with the source; a difference is the note `rows_differ`.
- One row off (`without`): the rules that make this row are removed. When others change with it, the note `joined_also_off` names them.

**Joined signs drawn** (`from: "drawn"`): 22 rows, from thickness and height of `-`, `=`, `.`, `x`, `H`. Good for every font without such signs.

**Arabic.** The engine sets each letter in its four forms with the rules of its own font, takes the finished shape and makes one glyph of it. So dots that a font keeps apart need no rules any more.
- Height keeps one size for all letters. A narrow letter grows at most 12 % in width, the rest is a longer join; a wide one gets narrower.
- The join always reaches 2 % over the edge of the cell, at the height of the tatweel of the same font.
- `one`: 1 cell each. `auto`: 2 cells for letters that would lose more than about 30 %. `two`: 2 cells each. لا has always 2 cells. U+FE80 to FEFC and six Persian letters: always 1 cell, for terminals that ask for the old codes.
- 13 vowel signs, width 0, sit where their own font puts them, also شدّة with a second sign.
- Joined signs do not work inside Arabic text: `=>` would point the wrong way. The same holds right after an Arabic word in a line of code, up to the next Latin letter: browsers and editors shape these signs together with the Arabic, from the right. Fira Code itself draws broken signs there; a font of this engine keeps them single and whole. This holds without an Arabic part too: then another font of the system draws the word, but the signs beside it still come from ours, and by the general rules `=>` came out as "greater or equal". So the scripts `arab` and `hebr` are always in the table of rules, without joined signs.
- Refused: fonts whose letters climb (Aref Ruqaa), fonts without forms. Left out: long ligatures, الله as one drawing, Quran signs.
- Upright also in the italic styles.
- Letters with an Arabic of their own (Kawkab Mono, Cascadia) lose their rules for it: all forms come from the chosen font.

**Bold and italic that do not exist:** first from a variable font (weight 700), then made: 5.5 % of the cell thicker, slope 10°. Lines, blocks and icons never change.

**Licence.** Four answers, each with the sentence that proves it.

| Answer | When |
|---|---|
| `allowed` | OFL without reserved name, Apache, MIT, BSD, CC0, CC BY, M+, WTFPL. Only when the licence is really **given**: its whole text, or a sentence such as "licensed under the ...", or its name alone, or exactly its own address. A name somewhere in the text is not enough. Whole words only |
| `allowed_with_new_name` | OFL with reserved name, Bitstream Vera, Ubuntu, GUST |
| `not_clear` | nothing found; "based on" a free licence; GPL, IPA, NC, SA, also for a part of the font; a free licence and a "no" in any record of the names or in the notice of an OTF; the free licence of a tool, a script, the source or another font; a word of a sold font (EULA, trial, personal use, purchase ...), also in the name of the font (`place` is `name`); a licence text beside the font that does not belong to it (`other_text`); a line about a reserved name that cannot be read; two licences that exclude each other; Bitstream Vera together with a licence that wants the whole |
| `forbidden` | "may not modify" and 20 similar phrases, CC ND; or the embedding field says "restricted" and no free licence is there |

- `forbidden`: no view, no download. `not_clear`: view yes, download only with `checked: true`.
- The new name is always needed. It may not contain a reserved name or a family name of a part, also not with other capitals or signs between.
- Copyright, trademark, licence lines of all parts are kept. The result carries the strictest embedding right.
- `not_clear` and made with `checked`: the result gets **no** free licence. Name 13, WHAT-IS-INSIDE.txt and `rights.licence` (empty) say the same, name 14 is empty, there is no OFL.txt for the whole. The lines of the free parts stay in `licences/` and in the list.
- Accents (U+0300 to U+036F and the like) take no cell in every style; their points in GPOS move along. Every other sign takes its number of cells from the first style.
- **A text belongs to a font** when one of its owners names the font, or keeps a word that the font has in its name, or is the owner of the font. The last one is not enough when he speaks of another font, or when the font says "all rights reserved": large firms give one font away and sell the next.
- **Reserved names** come from the font, from the text beside it, from the licence itself (Vera, Ubuntu), and from the list `reserved` in `page/fonts/fonts.json`. The question `kept` gives this list to the engine; the command line has it inside. Its patterns: letters, `^`, `\b`, `( | )`, `?`. A test is red when a line uses anything else.
- **A licence text can have parts**, one for each icon set: a line `==== Codicons 0.0.45 ==== EA60-EC84 ====` (or `all`) begins one. Each part is read by itself and the strictest answer counts. Into a mix go only the parts whose signs it really takes; owners and reserved names too. `RECIPE.json` with the shorter text gives the same result.
- Fonts of one family with the same licence text share one file in `licences/`.
- A font from the patcher of Nerd Fonts, dropped without a text: `WHAT-IS-INSIDE.txt` says that its icons have owners of their own, and where they are named.

## 3. Interface for the page

`web/build.sh` makes one script file (`target/web/engine.js`). No address is loaded, so `connect-src 'none'` can stay. Needed in the policy: `script-src ... 'wasm-unsafe-eval'`, `worker-src blob:`.

```js
const engine = startEngine(FONTGRAFT_MODULE, FONTGRAFT_WORKER, kept);   // kept: the list "reserved" of fonts.json, or nothing
const font   = await engine.open(file, licenceText);          // File or Blob; index as third value for collections
const v      = await engine.view(recipe, 'regular', text);    // v.files[0]: ArrayBuffer for new FontFace(name, buffer). null: a newer question came
const m      = await engine.make(recipe, checked);            // m.files[0]: the .zip; m.answer.stopped: why not
const r      = await engine.rights(recipe);                   // the same check, without building
const s      = await engine.shapes(fontNumber, 'E000-F8FF', 0, 500);   // icons as SVG paths, 1000 units
```
Every answer: `{ answer, files, ms, memory }`; only `open` gives the answer itself. A mistake: `{ error: { code, what } }`. After a stop in the middle a new worker reads all fonts again; their numbers stay.

**`open` gives**
```json
{ "font": 1, "file": "", "fonts_in_file": 1, "family": "", "style": "", "version": "", "bytes": 0, "units": 1000, "cell": 600, "line": 1.32,
  "weight": 400, "bold": false, "italic": false, "outlines": "ttf|otf", "variable": null, "glyphs": 0, "characters": 0, "rules_ok": true,
  "counts": { "latin": 0, "arabic": 0, "cyrillic": 0, "greek": 0, "lines": 0, "asian": 0, "icons": 0 },
  "arabic": "yes|none|no_forms|not_level", "joined": ["=>"], "choices": [{ "tag": "ss01", "name": "", "signs": "ag" }],
  "licence": { "answer": "", "name": "OFL", "proof": "", "place": "licence|copyright|address|trademark|description|name|text|other_text|embedding", "reserved": [],
               "embedding": { "value": 0, "word": "free|restricted|print_only|editable" } } }
```
`line` is the height of the line that the font has itself, as a part of the em. `weight` is corrected where the number in the file cannot be right: none, 1 to 9, or a bold below 600 (JetBrains Mono Bold says 558). `cell` is null when the font is not a coding font; a slip of rounding (0.3 % of the cell) is repaired and noted as `odd_widths`. `variable`: `{ "axes": [{tag,min,default,max}], "named": [{name,at}] }`.

**Recipe.** Everything except `letters.font` may be missing. A font is its number, `{ "font": 3, "at": { "wght": 350 } }`, or a list [regular, bold, italic, bold italic] with `null` for what is missing.
```json
{ "name": "Palm Code", "name_ar": "", "line": 1.3, "styles": ["regular", "bold", "italic", "bolditalic"],
  "letters": { "font": [1, 2], "choices": ["ss01", "zero"], "zero": "plain|dot|slash", "force": false, "cell": 0.6 },
  "joined": { "from": "letters|none|drawn|3", "rows": ["=>"], "without": ["!="], "signs": false, "more": ["ss03"] },
  "arabic": { "font": [4, 5], "cells": "one|auto|two", "scale": 1.0, "up": 0.0 },
  "groups": [ { "font": 6, "icons": "mono|normal", "chars": "E000-F8FF,F0000-10FFFD" },
              { "font": 7, "chars": "30,6C", "fit": "letters|fit|shrink|fill|keep", "cells": 1, "wins": true, "together": false,
                "overlap": 0, "margin": 0, "across": "left|middle|right", "upright": "top|middle|bottom|line", "scale": 1, "right": 0, "up": 0 } ],
  "draw": ["prompt", "lines", "blocks", "braille"] }
```
- `from` with a font is a number or a list, not a text. `rows` only with `drawn`; `without` only with a font or `letters`.
- "0O easier to tell apart": `zero`, or a choice whose `signs` hold `0`, or a group `"chars": "30"` with `wins` from another font.
- `force` presses the letters of a font for books into cells. It works, it does not look good (C).
- `line` is the height of a line as a part of the em. With another line, let the engine draw `lines` and `blocks`, or gaps show.
- `overlap`, `margin`: parts of the cell. `right`, `up`: parts of the em.

**`view` gives** `{ "made": { style, file, bytes, glyphs, characters, cell, units, parts, notes, joined }, "rights": … }`. **`make` gives** `{ "zip", "made": [4 x], "files", "same_characters", "rights" }`. `joined` is only filled by `make`. In the .zip: the styles, `OFL.txt`, `licences/`, `WHAT-IS-INSIDE.txt` (English and Arabic), `RECIPE.json` (works with the command line).

**`rights`**: `answer`, `licence` of the result, `clash` (two names or null), `name_ok`, `name_problem` `{code, word}`, `forbidden_names`, `parts` with `full_text` (false: a licence text must still be given, for example MIT for icons).

| Kind | Codes that need words |
|---|---|
| `stopped` | forbidden, not_clear, name_missing, name_too_long (27), name_letters, name_is_style, name_reserved |
| `error` | not_a_font, web_font, damaged, unsupported, not_fixed, letters_missing, no_such_font, too_many_glyphs, too_many_rules, own_result_damaged, bad_question; from the worker: memory, engine_stopped, browser |
| `notes` | arabic_over_line (`line`: the height that would be enough), arabic_squeezed, arabic_not_possible (`why`: no_arabic, no_forms, letters_not_level, layout_damaged), arabic_lost, bold_is_made, italic_is_made, joined_not_bold, joined_not_fixed, joined_none, joined_too_tangled, joined_rules_damaged, joined_other_thickness (`percent`), joined_odd_widths, joined_stays, joined_also_off, rows_differ, row_changes_width, no_such_drawing, no_such_choice, zero_not_possible, letters_resized, letters_pressed, odd_widths (`count`, `signs`: up to 12 of them), lines_have_gaps, otf_becomes_ttf, rules_damaged, broken_glyphs |

**Rules added to the contract**
- `open` also gives `private`: the private code points as text, `E0A0-E0A2,F015`.
- `letters.font`, `arabic.font`, `joined.from`, `groups[].font`: number or list [regular, bold, italic, bold italic], `null` for missing.
- With an italic from another font the page passes `joined.from` as the list of the upright font. Else the italic would bring its own signs.
- The page never builds a name, a licence sentence or a decision by itself. It shows `rights` and `notes`. Only exception: the reserved words. Their only home is `page/fonts/fonts.json`.
- Every code of `stopped`, `error`, `notes` has a text in `page/texts.csv`.
- A new version of the engine must give the same bytes for the five fixed recipes (`families/checksums.txt`, `tools/fixed.py`), or the change is written down.
- A font out of a collection stands in the recipe as `{ "file": "All.ttc", "index": 2 }`, counted from 0.

## 4. What to keep between two mixes

Kept by the engine: the opened fonts, the finished Arabic shapes of a font (they do not depend on size or cell), the rules of the font for joined signs. Everything else is built anew: it is fast enough, and nothing old can stay in it. The page keeps the last font on the screen until the new one is loaded, and calls `view`: it drops questions that are already out of date.

## 5. Numbers (M)

Apple M5, with other programs running at the same time.

| Mix | Command line | Chrome, engine alone | Chrome, from the change to the picture |
|---|---|---|---|
| 231 letters, 3,000 invented icons, joined signs, 255 Arabic letters in 4 forms, lines; 603 KB | 9 to 11 ms cold | first 29 ms, then 6.4 ms, at most 7 | 33 ms |
| Real letters (1,485), 22 drawn rows, Arabic, lines; 378 KB | | first 23 ms, then 4.5 ms | 33 ms |
| 27,000 invented signs as large as Asian ones; 8.8 MB | 32 to 35 ms | 52 ms, at most 55 | 67 ms |
| The same with `only` (just the text on the page); 44 KB | | 0.7 ms | 33 ms |

- 33 ms are two frames of the screen, so nothing is gained below that. The aim of 100 ms holds with every sign inside.
- `only` leaves out icons and other signs that the text does not need. Use it above 10,000 signs, else it changes little.
- Four styles and the .zip: 43 ms, with 27,000 signs 361 ms. Opening a font: 1 to 7 ms.
- Memory of the module: 11 to 14 MB; with 27,000 signs 163 MB (measured with the simple allocator of the first proof; the real module needs about a third).
- Module (28 December): 1.23 MB, 406 KB packed, 32-bit memory. Start mix in Node: checking the rights 29 ms the first time, then nothing; one style with 12,000 icons 31 ms, only the signs of a text 4 ms; four styles and the .zip 170 to 250 ms, 49 MB.

## 6. The web module

`web/build.sh` makes it, with 32-bit memory, for every browser of today. `web/try.mjs 20000` looks at size, times, memory, damaged fonts, and at what happens when the browser gives no more memory (the page then says so). It ran through on 28 December: 20,000 damaged fonts, 26,535 mixes, 0 stops.

| Needed | Version | Address | Size | Licence |
|---|---|---|---|---|
| Rust parts for the web, `rustup target add wasm32-unknown-unknown` | 1.101.0 | static.rust-lang.org | 23.38 MB (R) | MIT / Apache 2.0 |

No crate, no npm package. The table in `icons.rs` follows the public description of an MIT project: its notice (Ryan L McIntyre) must go into our licence list.

## 7. Proof (M)

`tools/families.sh` repeats the fixed ones, `tools/random.sh` the random ones. The numbers in this table are those of 27 and 28 December 2026.

| Judge | What it saw | Result |
|---|---|---|
| Own checker in Python (`tools/check.py`), written apart: every table, checksum, box, rule, width, name, family | 20 finished fonts in 5 families, 2,141 random ones | finished: no fault. Random: 2,139 good; 2, both from damaged fonts, with a small one (an empty list that was in the damaged font already; a wrong outer edge in `hhea`). One hint: an italic from another font has fewer characters (`same_characters: false`) |
| CoreText, glyph by glyph: width, corners, area | 20 finished fonts, 518 random mixes | all the same |
| CoreText against the reader, all fonts of one Mac | 271 fonts, 571,299 glyphs the same | the rest: variable system fonts that CoreText opens at another size; glyphs whose lines CoreText turns around; some glyphs of old fonts, see 8 |
| Chrome's sanitizer | 713 random fonts and all finished ones | not one message |
| Chrome's text engine | every joined row as wide as its signs, Arabic words in whole cells, vowel signs without room | good |
| Web module against command line, in Node and in the script engine of Safari | 38 files each | byte for byte the same |
| Random mixes | 8,000 | 6,225 fonts, the rest refused with a reason, 0 stops |
| Damaged fonts, with a stop at every overflow of a number | 60,000 | 40,597 fonts, 0 stops, slowest 30 ms |
| Tests in Rust | 49: 14 for licences (about 100 texts that must never be allowed), 16 for fonts as people drop them, 19 for mixes | good |
| The licence reader against all fonts of one Mac | 1,013 fonts, only their words | 345 allowed (OFL, Bitstream Vera, Apache), as many as before the reader wanted to know every sentence |
| The module itself (`web/try.mjs`) | 20,000 damaged fonts once, 1,000 at every check | 0 stops |
| The page in Safari's engine and in Chrome (`check.sh safari`) | one mix and one with a dropped font, both .zip files | byte for byte the same |
| "Nothing is sent" | the module imports no function; no request in Chrome, `connect-src 'none'` | good |

**Faults that the proofs found, all repaired:** a stop with a font whose cell is nearly 0; three kinds of single wrong bytes for which Chrome refuses a whole font; a wrong box around a glyph; Arabic letters with other widths in bold than in regular; a font wrongly called free because it is "based upon" a free one; the web module asked for a function from outside.

## 8. Not proven, not done

**Not proven**
1. Cascadia Code. JetBrains Mono, Fira Code, Kawkab Mono and Nerd Fonts are in the fixed families (`../tests/real`).
2. Windows, Linux, Firefox, real terminals and editors. Only CoreText, Chrome and the shape engine inside them were asked.
3. The look. A person who reads Arabic must judge it, above all س ش ص ض in one cell, and the weight beside the Latin letters.
4. Licence texts of paid coding fonts. The reader is not legal advice.
5. Some composite glyphs of old system fonts (for example 36 in one italic) stand up to 113 units elsewhere in CoreText. In the three that were checked, the box in the file agrees with the engine.
6. A font that was already damaged can come out with one ugly letter. It loads everywhere, and `broken_glyphs` counts what could not be read at all.

**Version 1.1, work packages**

| Package | What to do | Size (C) |
|---|---|---|
| WOFF2, WOFF as input | Brotli reader with its word list (122 KB), the glyph transform; inflate for WOFF. Until then the message `web_font` | 700 lines |
| CFF2 | `blend` and `vsindex` in `cff.rs`, weights from the store in `var.rs` | 150 lines |
| Variable output | one file with a weight axis; needs the same points in all styles | large, first a study |
| Hints after a change | hint variable fonts at the chosen weight (`cvar`), keep hints when only the size of the cell differs | 300 lines |
| Icon groups of Octicons and Weather | list of final numbers from the collection's own table | 50 lines and data |
| Color glyphs, Quran signs, الله | COLR for flat colors; the rest needs a decision about cells | open |
| More scripts in cells | Hebrew works as `groups` today; Syriac, Persian Nastaliq not | open |
| Fill up a style | an italic from another font lacks characters: take them slanted from the regular one | 40 lines |
| Report for a bought font | `open` already knows most of it: wrong widths, line heights, flags | 100 lines |
