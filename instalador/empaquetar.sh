#!/usr/bin/env bash
# Compila y crea los dos ZIP de la release en dist/: el del instalador y el de la pestaña Mods de Tequila.
#   Linux:            LLVM_MINGW=/ruta/llvm-mingw bash instalador/empaquetar.sh
#   Windows Git Bash: OBJETIVO=x86_64-pc-windows-msvc bash instalador/empaquetar.sh
# No uses x86_64-pc-windows-gnu: sus variables por hilo borran GetLastError dentro de las funciones
# interceptadas, y el juego puede fallar al leer archivos o el mando.
set -euo pipefail
cd "$(dirname "$0")/.."
T="${OBJETIVO:-x86_64-pc-windows-gnullvm}"
if [ -n "${LLVM_MINGW:-}" ]; then
  export PATH="$PATH:$LLVM_MINGW/bin"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER="$LLVM_MINGW/bin/x86_64-w64-mingw32-clang"
fi
R="${CARGO_TARGET_DIR:-target}/$T/release"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' instalador/version.toml)
N="Menyoo-ES-v$V"
S="dist/$N"
rm -rf "$S" "dist/$N.zip"
mkdir -p "$S/archivos/dll"
for par in dxgi:dxgi.dll version:version.dll asi:MenyooDX12.dll; do
  cargo build --locked --release --target $T -p menyoo-dx12-proxy --no-default-features --features "proxy-${par%%:*}"
  cp "$R/dxgi.dll" "$S/archivos/dll/${par##*:}"
done
cargo build --locked --release --target $T -p exportador-mapa
cp "$R/exportador_mapa.dll" "$S/archivos/"
cp instalador/Instalar.cmd "$S/"
cp instalador/LEEME.txt LICENSE "$S/"
cp instalador/instalar.ps1 config/menyooConfig.example.ini "$S/archivos/"
cp -r instalador/tequila "$S/archivos/tequila"

# El de Tequila: su lanzador coloca lo que hay en mods/ y enseña el .ini en los ajustes del mod.
Q="dist/$N-Tequila"
rm -rf "$Q" "$Q.zip"
mkdir -p "$Q/mods/compat/menyooespanol.dll" "$Q/mods/menyooStuff"
cp "$S/archivos/dll/MenyooDX12.dll" "$Q/mods/MenyooEspanol.dll"
cp instalador/tequila/profile.ini "$Q/mods/compat/menyooespanol.dll/"
cp "$S/archivos/exportador_mapa.dll" "$Q/mods/menyooStuff/"
sed -e 's/^waypoint_key = .*/waypoint_key = F2/' -e 's/^detached_cam_hotkey = .*/detached_cam_hotkey = NONE/' \
  config/menyooConfig.example.ini > "$Q/mods/menyooStuff/menyooConfig.ini"
cp LICENSE "$Q/"
cp instalador/LEEME.txt "$Q/README.txt"

cd dist
for z in "$N" "$N-Tequila"; do
  if command -v zip >/dev/null; then zip -qr "$z.zip" "$z"; else 7z a "$z.zip" "$z" >/dev/null; fi
  sha256sum "$z.zip"
done
