$ErrorActionPreference = "Stop"
$env:PATH = "C:\Users\AvadaGroup\.cargo\bin;$env:PATH"
cargo build --release --target wasm32-unknown-unknown -p aether-wasm
Copy-Item "target\wasm32-unknown-unknown\release\aether_wasm.wasm" "web\aether_core.wasm" -Force
Write-Output "Built web/aether_core.wasm"
