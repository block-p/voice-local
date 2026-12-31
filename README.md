# Voice local

An installable, mobile-first TinyASR transcription page. TinyASR recognizes speech in the browser with WebAssembly; the selected language pack is downloaded once and kept in IndexedDB so it can be reused offline. The microphone and imported audio stay on the device.

When WebGPU is available, [anomalyco/rune](https://github.com/anomalyco/rune) renders the waveform, language picker, playback controls, and interactive transcript in one canvas. Browsers without a WebGPU adapter use the plain HTML controls instead and never download the Rune bundle. TinyASR recognition runs with WebAssembly on the device and does not require WebGPU.

The page opens straight into an animated splash while it checks display support. It never downloads a language pack just to show the interface: packs load only when you record, import audio, or press Save pack, and are stored once in IndexedDB for offline reuse. The browser-appropriate UI module is fetched once and cached; the speech engine, support models and language packs download only when needed, are kept in persistent Cache Storage or IndexedDB, and are shown with live progress.

## Run locally

Rebuilding requires Rust with `wasm32-unknown-unknown`, Cargo, `wasm-bindgen` 0.2.131, Node.js and npm. Microphone access requires HTTPS, except on `localhost`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
./build.sh
python3 -m http.server 8000 -d public
```

Open `http://localhost:8000` or serve `public/` over HTTPS on your phone. The first visit fetches only the small page shell, styles, icons and pack-size index. The WebGPU bundle (or the lightweight formatter module for the HTML fallback) is cached on first use, while the speech runtime and language pack download only when you press Save pack, record, or import audio. Press Save pack online before going offline. On iPhone or iPad, use Safari's Share menu and choose **Add to Home Screen** for an app-like launch.

## Compressed Wi-Fi serving

For fast phone loading, run the following from the project directory. Supply your own Wi-Fi address with its subnet prefix, TLS certificate and private key. Keep the key outside public/. The build script already runs the compression step. Run it again after editing static files.

```sh
node compress.mjs
node helpers.mjs
node packs.mjs
python3 wifi.py 192.168.100.4/24 /path/to/cert.pem /path/to/key.pem
```

The server listens on port 18764 and limits clients to the selected subnet. It negotiates Brotli or gzip from target/encoded/ and falls back to the original files. Python's basic http.server command above serves the original files only. Use a trusted certificate for dependable service-worker caching.

## Cloudflare Pages

Cloudflare Pages serves the same site from `public/` but limits each static asset to 25 MiB. `cloudflare.mjs` builds a Pages bundle in `target/cloudflare/`:

- The two large language packs (`fa.tzf` and `en-ru-uk.tzf`) are split into two sub-20 MiB parts and precompressed with quality-11 Brotli. `sizes.json` lists the parts and the browser downloads and reassembles them through the normal pack flow, falling back to Hugging Face if a part fails.
- The Rune, formatter, runtime WASM, shell CSS/JS and pack parts are precompressed with Brotli and declared in `_headers`, so Pages serves our stronger compression and decodes it for clients without Brotli.
- `index.html` stays uncompressed in the bundle: Cloudflare serves `/index.html` as a redirect to `/`, so a `_headers` rule for it never matches the real `/` request and the edge would compress the file twice (breaking hard reloads). Cloudflare compresses the plain HTML once for `/`.
- A small `404.html` keeps missing files as real 404 responses instead of the Pages SPA fallback.

```sh
node cloudflare.mjs
wrangler pages deploy target/cloudflare --project-name tinyasr --branch main
```

`./deploy-cloudflare.sh` runs both steps. The project's `pages.dev` address is `tinyasr-3ij.pages.dev`; custom domains (for example `tinyasr.devs.dev`) need a CNAME to that host. The GitHub Pages workflow and the Wi-Fi/own-server flow keep using the unmodified `public/` directory.

The page stays quiet on the network until needed: it downloads only the shell and the UI module your browser can use (Rune for WebGPU, the much smaller formatter-only module otherwise). Language packs, the TinyASR engine and helper models download on demand with on-screen progress. Tap the download button on the language card (or record/import) while online to save a pack for offline use. Auto-detect starts in Persian until it learns a language from speech; it loads its detector and any newly detected pack only when needed. Use Save pack in auto mode to prepare both the detector and the current pack.

## How it works

- The TinyASR WebAssembly runtime, Silero VAD model, and page shell are served with the app, but downloaded only when needed.
- `node packs.mjs` prepares English (shared with Russian and Ukrainian) and Persian on the computer. It caches the original Hugging Face downloads in target/. The Wi-Fi server supplies Brotli or gzip from target/encoded/, and ordinary static servers can supply raw packs from public/packs/. Keep public/packs/sizes.json with its matching models.
- Other languages, or missing local packs, download directly from Hugging Face. The browser saves each selected pack in IndexedDB. A saved pack can be used without another transfer while browser storage persists.
- `node helpers.mjs` prepares compressed copies of the smaller support models. The original .gz files remain available for older clients.
- Audio is resampled and transcribed in the browser. No audio is sent to a service.
- The browser may ask for microphone access only when you tap **Start recording**.

## Fast loads, caching and download feedback

- **Instant first paint.** `index.html` contains an inline splash (animated waveform, progress bar and status line) so something appears immediately while WebGPU support is checked. For WebGPU browsers the splash switches to real byte progress while the Rune module and WASM download, then fades into the canvas. For the HTML fallback it fades into the controls as soon as the adapter check fails, so the fallback does not wait for any Rune download.
- **Two UI bundles.** `build.sh` builds the full Rune canvas UI (`public/rune/app.js` + `app_bg.wasm`, Cargo feature `ui`) and a formatter-only WASM module (`public/formatter/formatter.js` + `formatter_bg.wasm`, no Rune). Browsers without WebGPU only fetch the formatter module, which is about a third of the raw size and much smaller compressed. The formatter module loads in the background after idle or first interaction and is cached on first download.
- **No automatic pack downloads.** Opening the page makes no request to `/runtime/` or any `.tzf` pack. Packs download only on record, import, file drop or Save pack, with an animated progress bar (determinate when the server supplies a length, an indeterminate sweep and MB counter otherwise) and a saved-state check animation. Saves go to IndexedDB; the same pack is never downloaded again while storage persists.
- **Persistent runtime cache.** Engine and support assets (`tinyasr-relaxed.wasm` with fallback to `tinyasr.wasm`, `silero_vad.onnx.gz`, `tinypar.tpar.gz`, `tinylid.bin.gz`) are fetched once through a shared Cache Storage version (`voice-local-assets-v…`) with in-flight request deduplication, streamed decoded bytes, and aggregate progress for the speech engine. Cached copies are reused offline.
- **Lean service worker.** `public/sw.js` precaches only the tiny shell (`index.html`, versioned `styles.css`, manifest, icons, `packs/sizes.json`), not the Rune bundle or packs. Rune, formatter and runtime assets live in the versioned asset cache; old shell and asset cache versions are removed on activation. `compress.mjs` derives the cache versions and `?v=` hashes from content, so a rebuild invalidates only what changed.
- **Animated status everywhere.** The HTML fallback shows spinner/indeterminate, determinate progress (with MB and percentage when the server provides a length), and completion checkmarks for the engine, the formatter module and the language pack, plus the busy mic pulse. The Rune canvas shows the same engine and pack progress via its animated ring and progress rows. Prefers-reduced-motion disables the animations and shows static progress instead.
- **Offline reload.** After an online visit that loaded the shell and UI module, and a completed Save pack (which also caches the engine assets), a reload needs no network: the shell and modules come from Cache Storage and the pack comes from IndexedDB. Uncompressed and Brotli/gzip Wi-Fi serving both work. `python3 -m http.server` (or GitHub Pages) serves the raw files; `wifi.py` serves the precompressed `target/encoded/` files, and the Cloudflare bundle serves precompressed files plus split pack parts.

TinyASR supports about 75 languages across its language packs. Selecting a language chooses its matching pack. Auto-detect can download additional packs as the detected language changes. Tap a transcript word to play from there.

## Licenses

TinyASR and the recognition code are GPL-3.0-or-later. Rune is MIT licensed. See `THIRD_PARTY_NOTICES.md` and the license files in this folder before redistributing.

## Local Markdown notes

Microphone recordings and imported files use the same formatter. Switch modes on the same transcript without running speech recognition again.

- **Smart** combines a small neural style classifier, a boundary BiGRU, pauses, punctuation, list sequences and bilingual lexical rules. Without a spoken command, it only infers styles with clear evidence: questions, direct tasks, bold/italic phrasing, and introduced list sections. Headings, subheadings, code, quotes, important notes and bullets require a spoken command or list cue, so ordinary prose stays a paragraph. Review inferred styles before sharing.
- **Dictation** uses spoken formatting commands. Try “heading Shopping list bullet point Milk bullet point Bread” or «عنوان خرید مورد بعدی شیر مورد بعدی نان». Say “new paragraph” or «پاراگراف جدید» to return to body text. Standalone emphasis commands include “Make this bold”, “write this in italic”, «این متن رو بولد کن» and «این جمله رو ایتالیک کن».
- **Raw** shows the original recognition result including spoken commands.

Use the formatting controls to correct block styles after transcription. The chooser exposes 13 styles: Heading, Subheading, Paragraph, Bullet, Numbered, Task, Completed, Quote, Important, Question, Code, Bold and Italic. Copy or download the formatted result as Markdown, or switch to Raw for plain text. Every block keeps its source range in the unmodified transcript, so tap-to-play still follows the spoken words. Once the formatter module has loaded (it is cached after first download), formatting requires no network requests.

## Formatter architecture

Smart mode runs entirely inside the existing WebAssembly module:

- `src/style.rs` implements a 513 KiB quantized feed-forward style MLP that scores 11 block classes (Body, Task, Title, Sub, Bullet, Important, Question, Quote, Code, Bold, Italic). It uses hashed word, bigram, prefix and suffix features in 16,384 buckets with a 32-unit hidden layer. `build.rs` trains it deterministically at build time from `src/examples.tsv`; `src/training/examples_gen.py` generates that bilingual file (18,779 examples across 480 lines), including declarative prose that mentions formatting words plus 5,000 real non-question MASSIVE training utterances (`src/training/prose_en.txt` and `prose_fa.txt`) so ordinary sentences and assistant commands are not mistaken for headings, code or commands. `src/neural.rs` adds learned blocks, boundaries and hints on top of the style predictions.
- `src/bigru.rs` runs a 3.8 MiB int8 bidirectional GRU over normalized words, lexical classes and preceding punctuation. It has 40 hidden units per direction, a 16,384-bucket word vocabulary and 8 output tags. Each new recording and paragraph resets its state.
- `src/neural.rs` combines BiGRU boundary predictions with explicit heading, task-sequence, question, important-note and compound-item patterns. Heading hints are limited to sentence/paragraph starts or an active list section, so words like “tasks” inside an ordinary sentence do not split it. `src/notes.rs` turns those hints into Markdown blocks, applies spoken commands and manual overrides, and in Smart mode compares a leading formatting word against the whole-sentence style prediction so narrative prose such as “Important note was on the table yesterday” stays a paragraph. Comma-separated prose without a list introduction stays a paragraph rather than becoming bullets. `src/context.rs` holds the bilingual token-class lexicon.
- `src/intent.bin` retains the earlier phrase scorer as a fallback for short utterances.

The previous release lacked the standalone Bold/Italic block kinds and used an older 5-class hashed classifier and a 16-unit BiGRU (773 KB). The current models add the expanded style set and the larger recurrent boundary model while keeping the same offline WASM deployment.

## Reproducing the neural formatter

Check out [MASSIVE 1.1](https://amazon-massive-nlu-dataset.s3.amazonaws.com/amazon-massive-dataset-1.1.tar.gz) with SHA-256 `4cba5faa11c71437928e17cb1b9b3d8b8e727e7ea363a3a9a8045e19c0491577` and extract the en-US and fa-IR JSONL files into `1.1/data`. Then prepare the corpus:

```sh
python3 src/training/prepare.py 1.1/data target/corpus
rustc --edition 2024 -O src/training/fit.rs -o target/corpus/fit
rustc --edition 2024 -O src/training/slots.rs -o target/corpus/slots
target/corpus/slots target/corpus/train.tsv >src/training/slots.txt
target/corpus/fit target/corpus/train.tsv src/intent.bin target/corpus/dev.tsv target/corpus/test.tsv
```

Regenerate the bilingual style examples and rebuild the app:

```sh
python3 src/training/examples_gen.py > src/examples.tsv
cargo build --release
./build.sh
```

`build.rs` retrains the quantized style MLP whenever `src/examples.tsv` or `build.rs` changes, and writes the weights into the wasm build output. To retrain the boundary BiGRU from the prepared corpus:

```sh
mkdir -p target/gru
python3 src/training/sequences.py target/corpus/train.tsv target/gru/train.tsv
rustc --edition 2024 -O -C target-cpu=native src/training/bigru_fit.rs -o target/gru/fit
target/gru/fit target/gru/train.tsv src/bigru.bin
./build.sh
```

The sequence generator creates 110,000 bilingual training sequences (about 2.14 million tokens) from training-only MASSIVE spans and author-written templates. `bigru_fit.rs` runs four passes with lexical masking and writes the quantized weights to `src/bigru.bin`.

## Evaluation

The selection suite contains 1,000 generated notes (100 each for shopping, tasks, mixed lists, corpus-derived food slots and paragraphs in both languages) plus 32 authored bilingual challenges, 516 cases per language. The separate 600-case holdout uses fresh unpunctuated examples and prose. Compile the same render driver for the baseline and current formatter:

```sh
mkdir -p target/gru/out
OUT_DIR="$PWD/target/gru/out" rustc --edition 2024 -O build.rs -o /tmp/style_build
OUT_DIR="$PWD/target/gru/out" /tmp/style_build
OUT_DIR="$PWD/target/gru/out" rustc --edition 2024 -O src/training/render.rs -o target/gru/current
python3 src/training/benchmark.py target/gru/train.tsv target/corpus/test.tsv target/gru/baseline target/gru/current
python3 src/training/holdout.py target/gru/train.tsv target/gru/baseline target/gru/current
python3 src/training/prose_eval.py target/gru/current target/corpus/1.1/data
```

| Suite | Previous exact | Current exact | Previous F1 | Current F1 |
|---|---:|---:|---:|---:|
| Selection en-US (516) | 252 | 516 | 70.92% | 100.0% |
| Selection fa-IR (516) | 191 | 516 | 62.33% | 100.0% |
| Holdout Persian (300) | 129 | 300 | 75.28% | 100.0% |
| Holdout English (300) | 154 | 298 | 80.43% | 99.84% |

The 120 holdout prose cases remain intact in both languages, the standalone style spot check is 86/86, and an additional 87-case adversarial prose and spoken-command suite passes. `prose_eval.py` also checks the real MASSIVE test split: 2,974 Persian and 2,974 English utterances preserve all words with zero unexpected heading, subheading, bullet, numbered, important, quote, code or italic blocks. Persian yields 2,623 paragraphs, 320 bold questions and 31 tasks; English yields 2,531 paragraphs, 408 bold questions and 52 tasks. A separate check on 244 intro paragraphs from Persian Wikipedia found no wrong block style: 239 were byte-identical, 4 only escaped literal Markdown characters in prose, and 1 inline numbered enumeration became a numbered list. The two English holdout misses are the synthetic adjacency “butter chicken”, which Smart formats as the dish name while the generator labels them as separate items. Exact match compares the whole Markdown document; block F1 compares counts of identical nonempty Markdown lines within each note, ignoring order. Neither measures microphone recognition. Unfamiliar item names, genuinely ambiguous compounds and unstated section boundaries can still merge or split items; use Raw to see every spoken word. See `THIRD_PARTY_NOTICES.md` for dataset attribution.
