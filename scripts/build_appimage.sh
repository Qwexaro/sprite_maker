#!/usr/bin/env bash
set -euo pipefail

APP_NAME="SpriteMaker"
APP_ID="sprite-maker"
BIN_NAME="sprite_maker"
ARCH="x86_64"
GH_USER="qwexaro"
VERSION=$(grep -m1 "^version" Cargo.toml | cut -d '"' -f2)

echo "1. Сборка релизного бинарника..."
cargo build --release

echo "2. Подготовка структуры AppDir..."
rm -rf AppDir
mkdir -p AppDir/usr/bin
mkdir -p AppDir/usr/lib
mkdir -p AppDir/usr/share/icons/hicolor/256x256/apps
mkdir -p AppDir/usr/share/applications
mkdir -p AppDir/usr/share/metainfo

cp "target/release/${BIN_NAME}" "AppDir/usr/bin/${APP_NAME}"
chmod +x "AppDir/usr/bin/${APP_NAME}"

echo "3. Упаковка libonnxruntime.so и сторонних зависимостей..."
ORT_LIBS=$(find "${HOME}/.cache/ort.pyke.io" target/release -name "libonnxruntime*.so*" 2>/dev/null || true)
if [ -n "${ORT_LIBS}" ]; then
    for lib in ${ORT_LIBS}; do
        cp -L "${lib}" AppDir/usr/lib/
    done
fi

ldd "target/release/${BIN_NAME}" | awk '/=> \// {print $3}' | while read -r lib; do
    base=$(basename "$lib")
    case "$base" in
        libc.so*|libm.so*|libdl.so*|librt.so*|libpthread.so*|libgcc_s.so*|libstdc++.so*|ld-linux*|libGL*|libEGL*|libX11*|libxcb*|libwayland*|libdrm*|libgbm*|libvulkan*|libfontconfig*|libfreetype*|libdbus*|libglib*|libgobject*|libgio*|libgtk*|libgdk*|libpango*|libcairo*|libatk*)
            ;;
        *)
            cp -nL "$lib" AppDir/usr/lib/ 2>/dev/null || true
            ;;
    esac
done

python3 - << 'EOF'
import zlib, struct

w, h = 256, 256
raw = bytearray()
for y in range(h):
    raw.append(0)
    for x in range(w):
        nx, ny = (x / w) * 2 - 1, (y / h) * 2 - 1
        if max(abs(nx), abs(ny)) > 0.92:
            raw.extend((0, 0, 0, 0))
        elif (nx * nx + ny * ny) ** 0.5 < 0.48:
            raw.extend((56, 189, 248, 255))
        elif ((x // 32) + (y // 32)) % 2 == 0:
            raw.extend((210, 215, 225, 255))
        else:
            raw.extend((45, 52, 66, 255))

def chunk(tag, data):
    return struct.pack("!I", len(data)) + tag + data + struct.pack("!I", zlib.crc32(tag + data) & 0xffffffff)

png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack("!IIBBBBB", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(bytes(raw))) + chunk(b"IEND", b"")
with open("AppDir/sprite-maker.png", "wb") as f:
    f.write(png)
EOF

cp "AppDir/${APP_ID}.png" AppDir/.DirIcon
cp "AppDir/${APP_ID}.png" "AppDir/usr/share/icons/hicolor/256x256/apps/${APP_ID}.png"

cat << EOF > "AppDir/${APP_ID}.desktop"
[Desktop Entry]
Type=Application
Name=SpriteMaker
Comment=AI Background Remover & Sprite Generator
Exec=env APPIMAGE_EXTRACT_AND_RUN=1 AppRun
Icon=${APP_ID}
StartupWMClass=${APP_ID}
Categories=Graphics;2DGraphics;
Terminal=false
X-AppImage-Version=${VERSION}
EOF
cp "AppDir/${APP_ID}.desktop" AppDir/usr/share/applications/

cat << EOF > "AppDir/usr/share/metainfo/io.github.qwexaro.sprite_maker.metainfo.xml"
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>io.github.qwexaro.sprite_maker</id>
  <name>SpriteMaker</name>
  <summary>AI Background Remover &amp; Sprite Generator</summary>
  <developer id="io.github.qwexaro">
    <name>Qwexaro</name>
  </developer>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>Unlicense</project_license>
  <description>
    <p>Fast desktop AI background remover and transparent PNG sprite generator written in Rust.</p>
  </description>
  <launchable type="desktop-id">sprite-maker.desktop</launchable>
  <content_rating type="oars-1.1" />
  <releases>
    <release version="${VERSION}" date="2026-12-12" />
  </releases>
  <url type="homepage">https://github.com</url>
</component>
EOF

printf '#!/usr/bin/env bash\n' > AppDir/AppRun
cat << 'EOF' >> AppDir/AppRun
HERE="$(dirname "$(readlink -f "${0}")")"
export LD_LIBRARY_PATH="${HERE}/usr/lib:${LD_LIBRARY_PATH:-}"

DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/SpriteMaker"
mkdir -p "${DATA_DIR}"
cd "${DATA_DIR}"

exec "${HERE}/usr/bin/SpriteMaker" "$@"
EOF
chmod +x AppDir/AppRun

echo "4. Поиск или скачивание appimagetool..."
if command -v appimagetool >/dev/null 2>&1; then
    APPIMAGETOOL="appimagetool"
else
    TOOL_HOST="https://github.com"
    TOOL_REPO="/AppImage/appimagetool"
    TOOL_FILE="/releases/download/continuous/appimagetool-x86_64.AppImage"

    if [ ! -f appimagetool-x86_64.AppImage ]; then
        curl -fL "${TOOL_HOST}${TOOL_REPO}${TOOL_FILE}" -o appimagetool-x86_64.AppImage
        chmod +x appimagetool-x86_64.AppImage
    fi
    APPIMAGETOOL="./appimagetool-x86_64.AppImage --appimage-extract-and-run"
fi

echo "5. Упаковка AppImage с метаданными обновлений (.zsync)..."
GH_REPO="sprite_maker"
if [ -n "${GITHUB_REPOSITORY:-}" ]; then
    GH_REPO="${GITHUB_REPOSITORY##*/}"
elif git remote get-url origin >/dev/null 2>&1; then
    DETECTED_REPO=$(git remote get-url origin | sed -E 's#(git@|https://)github\.com[:/][^/]+/([^/.]+)(\.git)?#\2#')
    if [ -n "${DETECTED_REPO}" ]; then
        GH_REPO="${DETECTED_REPO}"
    fi
fi

UPDATE_INFO="gh-releases-zsync|${GH_USER}|${GH_REPO}|latest|${APP_NAME}-*${ARCH}.AppImage.zsync"
echo "Вшита строка обновлений: ${UPDATE_INFO}"

ARCH=${ARCH} ${APPIMAGETOOL} -u "${UPDATE_INFO}" AppDir "${APP_NAME}-${ARCH}.AppImage"
chmod +x "${APP_NAME}-${ARCH}.AppImage"
echo "Готово: ${APP_NAME}-${ARCH}.AppImage (и ${APP_NAME}-${ARCH}.AppImage.zsync)"
