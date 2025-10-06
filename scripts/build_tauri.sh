#!/bin/bash

CONFIG_FILE="./core/src-tauri/tauri.conf.json"

PRODUCT_NAME=$(jq -r '.productName' "$CONFIG_FILE")
VERSION=$(jq -r '.version' "$CONFIG_FILE")

echo "PRODUCT_NAME: $PRODUCT_NAME"
echo "PRODUCT_VERSION: $VERSION"

# Default values for arguments
runner="cargo-xwin"
target="x86_64-pc-windows-msvc"
features=""

# Process incoming arguments
while [[ $# -gt 0 ]]
do
    key="$1"
    case $key in
        --runner)
        runner="$2"
        shift # past argument
        shift # past value
        ;;
        --target)
        target="$2"
        shift # past argument
        shift # past value
        ;;
        --features)
        features="$2"
        shift # past argument
        shift # past value
        ;;
        *)    # unknown option
        shift # past argument
        ;;
    esac
done

folder_path="./core/src-tauri"

# 进入指定文件夹
cd "$folder_path" || {
    echo "无法进入文件夹: $folder_path"
    exit 1
}

echo "Running cargo tauri build with runner $runner and target $target and features $features"

#cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc

# Running the cargo tauri build command with dynamic runner and target
cargo tauri build --runner $runner --target $target --features $features

# 进入指定文件夹
cd "../../" || {
    echo "无法进入文件夹: ../.."
    exit 1
}

pwd

OUTPUT_NAME="${PRODUCT_NAME}@${VERSION}.exe"

# 重命名输出文件，根据需要调整路径和文件名
mv "./target/x86_64-pc-windows-msvc/release/$PRODUCT_NAME.exe" "./target/x86_64-pc-windows-msvc/release/$OUTPUT_NAME"

OUTPUT_FILE="$HOME/Downloads/$OUTPUT_NAME"

if [ -f "$OUTPUT_FILE" ]; then
  echo "$OUTPUT_FILE exists"
  rm -rf "$OUTPUT_FILE"
fi

upx -o "$OUTPUT_FILE" "./target/x86_64-pc-windows-msvc/release/$OUTPUT_NAME"