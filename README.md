# lapce-jinja
Lapce plugin for the Jinja2 language, which provides the LSP through [jinja-lsp](https://github.com/uros-5/jinja-lsp)

## build wasm 
```bash
cargo build --target wasm32-wasip1 --release
cp target/wasm32-wasip1/release/lapce-jinja.wasm ~/.local/share/lapce-nightly/plugins/hell-of-the-devil.lapce-jinja/
```

# Thanks to
[lapce] https://github.com/lapce/lapce
[jinja-lsp] https://github.com/uros-5/jinja-lsp
