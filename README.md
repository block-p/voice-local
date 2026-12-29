# Voice local

An installable, mobile-first TinyASR transcription page. TinyASR recognizes speech in the browser with WebAssembly; the selected language pack is downloaded once and kept in IndexedDB so it can be reused offline. The microphone and imported audio stay on the device.

When WebGPU is available, [anomalyco/rune](https://github.com/anomalyco/rune) renders the waveform, language picker, playback controls, and interactive transcript in one canvas. Browsers without a WebGPU adapter use the plain HTML controls instead. TinyASR recognition runs with WebAssembly on the device and does not require WebGPU.

## Run locally

Rebuilding requires Rust with `wasm32-unknown-unknown`, Cargo, `wasm-bindgen` 0.2.131, Node.js and npm. Microphone access requires HTTPS, except on `localhost`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
./build.sh
python3 -m http.server 8000 -d public
```

Open `http://localhost:8000` or serve `public/` over HTTPS on your phone. Download a language pack on the phone before going offline. On iPhone or iPad, use Safari's Share menu and choose **Add to Home Screen** for an app-like launch.

## Compressed Wi-Fi serving

For fast phone loading, run the following from the project directory. Supply your own Wi-Fi address with its subnet prefix, TLS certificate and private key. Keep the key outside public/. The build script already runs the compression step. Run it again after editing static files.

```sh
node compress.mjs
node helpers.mjs
node packs.mjs
python3 wifi.py 192.168.100.4/24 /path/to/cert.pem /path/to/key.pem
```

The server listens on port 18764 and limits clients to the selected subnet. It negotiates Brotli or gzip and falls back to the original files. Python's basic http.server command above serves the original files only. Use a trusted certificate for dependable service-worker caching. After the interface appears, the browser downloads Persian if it is not already saved. Auto-detect starts in Persian until it learns a language from speech. The engine and other packs load on demand. Save the pack online first for offline use. Auto-detection needs the detector cached too, so use Save pack in auto mode to prepare it.

## How it works

- The TinyASR WebAssembly runtime, Silero VAD model, and page shell are served with the app.
- `node packs.mjs` prepares English (shared with Russian and Ukrainian) and Persian on the computer. It caches the original Hugging Face downloads in target/. The Wi-Fi server supplies Brotli or gzip from target/encoded/, and ordinary static servers can supply raw packs from public/packs/. Keep public/packs/sizes.json with its matching models.
- Other languages, or missing local packs, download directly from Hugging Face. The browser saves each selected pack in IndexedDB. A saved pack can be used without another transfer while browser storage persists.
- `node helpers.mjs` prepares compressed copies of the smaller support models. The original .gz files remain available for older clients.
- Audio is resampled and transcribed in the browser. No audio is sent to a service.
- The browser may ask for microphone access only when you tap **Start recording**.

TinyASR supports about 75 languages across its language packs. Selecting a language chooses its matching pack. Auto-detect can download additional packs as the detected language changes. Tap a transcript word to play from there.

## Licenses

TinyASR and the recognition code are GPL-3.0-or-later. Rune is MIT licensed. See `THIRD_PARTY_NOTICES.md` and the license files in this folder before redistributing.

## Local Markdown notes

Microphone recordings and imported files use the same formatter. Switch modes on the same transcript without running speech recognition again.

- **Smart** uses pauses, punctuation, list sequences and a small classifier trained on English and Persian examples. Uncertain predictions default to paragraphs. Review inferred styles before sharing.
- **Dictation** uses spoken formatting commands. Try “heading Shopping list bullet point Milk bullet point Bread” or «عنوان خرید مورد بعدی شیر مورد بعدی نان». Say “new paragraph” or «پاراگراف جدید» to return to body text.
- **Raw** shows the original recognition result including spoken commands.

Use the formatting controls to correct block styles after transcription. Copy or download the formatted result as Markdown, or switch to Raw for plain text. The classifier is generated from src/examples.tsv by build.rs and included in the app's WebAssembly. Formatting requires no network requests.

## Reproducing the neural formatter

Smart mode uses two small neural networks inside the existing WASM. A 24-unit phrase model scores requests, queries, food, calendar events and other text. A 20-unit network uses a five-token context window and the current section to suggest headings, item boundaries and important notes. The Markdown rules combine these with timing, punctuation and the original phrase scorer. All source ranges refer to the unmodified transcript. Raw mode bypasses formatting. No recordings or transcripts are collected for training.

The normal release build uses src/intent.bin and src/training/slots.txt. To regenerate these assets offline from a local copy of [MASSIVE 1.1](https://amazon-massive-nlu-dataset.s3.amazonaws.com/amazon-massive-dataset-1.1.tar.gz) with SHA-256 4cba5faa11c71437928e17cb1b9b3d8b8e727e7ea363a3a9a8045e19c0491577, extract the en-US and fa-IR JSONL files into 1.1/data and run

```sh
python3 src/training/prepare.py 1.1/data target/corpus
rustc --edition 2024 -O src/training/fit.rs -o target/corpus/fit
rustc --edition 2024 -O src/training/slots.rs -o target/corpus/slots
target/corpus/slots target/corpus/train.tsv >src/training/slots.txt
target/corpus/fit target/corpus/train.tsv src/intent.bin target/corpus/dev.tsv target/corpus/test.tsv
./build.sh
```

The train partition yielded 11,868 English and 11,463 Persian deduplicated phrases, including 839 slot spans. The build trains the boundary network on generated sequences and class sequences derived from those spans. The phrase model matched 2,675 of 3,016 held-out English labels and 2,446 of 2,795 Persian labels. These labels approximate intent. They do not measure end-to-end formatting or audio recognition. Many everyday utterances have no direct equivalent in the training corpus. Unknown terms can still merge, and repeated headings are collapsed only in Smart mode. See THIRD_PARTY_NOTICES.md for attribution.

## Bilingual BiGRU

The deployed Smart formatter adds an int8 bidirectional GRU over normalized words, lexical classes and punctuation. It retains the earlier phrase classifier, timing, manual formatting and explicit Markdown rules. Each new recording resets the recurrent states. The model runs in WebAssembly and requires no API or separate download.

For training, prepare the MASSIVE TSVs above. The sequence generator combines training-only utterances and annotated spans from MASSIVE 1.1 with author-written templates. See THIRD_PARTY_NOTICES.md for attribution. There are 55,000 unique generated notes in each language, 2,248,920 tokens altogether. They are synthetic examples with approximate labels. The second training run masks some token identities to encourage contextual predictions. The optimizer runs four passes with 16 hidden units in each direction and exports quantized weights.

```sh
mkdir -p target/gru
python3 src/training/sequences.py target/corpus/train.tsv target/gru/train.tsv
rustc --edition 2024 -O -C target-cpu=native src/training/bigru_fit.rs -o target/gru/fit
target/gru/fit target/gru/train.tsv src/bigru.bin
sh build.sh
OUT_DIR="$PWD/target/gru" rustc --edition 2024 -O build.rs -o target/gru/train-base
OUT_DIR="$PWD/target/gru" target/gru/train-base
OUT_DIR="$PWD/target/gru" rustc --edition 2024 -O src/training/render.rs -o target/gru/current
```

For comparison, compile the same render driver against the previous release as target/gru/baseline. The selection suite consists of 1,000 generated notes plus 32 authored cases. The final gate uses a separate 600 generated notes covering lists, both section orders and ordinary prose. It excludes exact normalized training inputs. Vocabulary and patterns can overlap. Exact match compares the entire Markdown document. Block F1 compares counts of identical nonempty Markdown lines within each note, ignoring order. Neither tests microphone recognition.

```sh
python3 src/training/benchmark.py target/gru/train.tsv target/corpus/test.tsv target/gru/baseline target/gru/current
python3 src/training/holdout.py target/gru/train.tsv target/gru/baseline target/gru/current
```

| Final set | Previous exact | BiGRU exact | Previous block F1 | BiGRU block F1 |
|---|---:|---:|---:|---:|
| Persian | 74/300 | 129/300 | 45.62% | 75.28% |
| English | 83/300 | 154/300 | 47.07% | 80.43% |

Both versions kept all 120 prose examples intact. Unfamiliar item names, ambiguous compounds and unstated section boundaries can still lead to merged or split items. Use Raw to see every spoken word, including transitions omitted from formatted checklists.
