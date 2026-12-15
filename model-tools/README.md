# Invoker V3 / Ada graph adaptation inputs

The original V2 recipe was graph adaptation, not acoustic fine-tuning. Preserve the 44 reviewed pronunciation rows and original additional text from Voice-invoker commit 311d71e1a72848c1476744a9a077dc83db0b3247 in legacy-v2/ (copied unchanged). V2 stays byte-for-byte unchanged. Its archive SHA256: dcba103f27b209415fae50065d420ab59f171bff7da047f60f3801c09de8ba90.

Generate a new seed with the extracted V2 graph:
```
cargo run -p ada --locked -- --prepare-v3 model-Gr.fst v3-seed
```
Outputs extra.txt (deduplicated original and newly generated command lines), oov.txt, oov-frequency.tsv and legacy-reviewed.dic. All are synthetic vocabulary inputs, not speech samples or measured frequencies of real gameplay. Keep upstream generic language model and dictionary; do not train exclusively on command strings. Do not mix the negative evaluation set into adaptation. OOV checks are against V2 and must be repeated against the actual upstream compile dictionary.

External Linux/WSL graph build: acquire the matching small Russian 0.22 compilation package (official Russian compile package linked at https://alphacephei.com/vosk/lm : https://alphacephei.com/vosk/models/vosk-model-ru-0.22-compile.zip ; confirm checksum and exact compatibility before use), install trusted Kaldi 5.5.1172 / OpenFst 1.8.4 / OpenGRM 1.3.17 / Phonetisaurus 0.3.0 as in V2. Review upstream path.sh and compile-graph.sh, set KALDI_ROOT. Append seed extra.txt to the existing db/extra.txt, merge legacy-reviewed.dic into db/extra.dic without dropping original entries; generate G2P candidates for words absent in the compile dictionary and verify stress and phones against model inventory. Only after review, compile the matching lgraph (HCLr/Gr and associated symbol files). Keep original acoustic model and compatible i-vector/config files. Never mix graph files from incompatible acoustic models. Run decode.sh and Ada native smoke tests before packaging. The V3 candidate is not built yet. Upstream recipe: https://alphacephei.com/vosk/lm . Preserve separate V2 fallback; release only after license checks and independent audio validation.

CI exports the seed in v2-vocabulary-report. It does not execute external training scripts or publish V3.
