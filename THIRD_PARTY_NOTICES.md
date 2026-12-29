# Third-party notices

## TinyASR

The TinyASR WebAssembly runtime and browser recognition implementation come from [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr), which provides the [TelegramMessenger/TinyASR model repository](https://huggingface.co/TelegramMessenger/TinyASR). TinyASR is licensed under GNU GPL version 3 or later. The model card asks applications that distribute the model or library to release their source under the same license. The TinyASR license is included as `LICENSE-TinyASR`.

## Rune

The entire app interface uses [anomalyco/rune](https://github.com/anomalyco/rune), licensed under MIT. Its MIT license is included as `LICENSE-Rune`.

## Local Smart mode training

The phrase weights and the token classes in src/training/slots.txt derive from [Amazon Science MASSIVE 1.1](https://github.com/alexa/massive), FitzGerald et al., 2022, [MASSIVE](https://arxiv.org/abs/2204.08582), licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). MASSIVE includes and localizes [SLURP](https://aclanthology.org/2020.emnlp-main.588/) by Bastianelli, Vanzo, Swietojanski and Rieser, 2020, also [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). We normalized and deduplicated en-US and fa-IR examples, mapped intents and slots to coarse classes, and trained quantized neural networks. The authors do not endorse the app.

The BiGRU training generator also uses MASSIVE 1.1 training phrases and slots to construct synthetic bilingual sequences. The app bundles the resulting quantized weights.
