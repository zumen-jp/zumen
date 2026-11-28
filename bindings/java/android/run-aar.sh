#!/bin/sh
# 組み立てた Android AAR から classes.jar と x86_64 のネイティブライブラリを取り出し、
# エミュレーター（API 31）で適合テストを流す（#958・決定 0224）。
# 使い方: sh bindings/java/android/run-aar.sh <zumen-android.aar> [作業ディレクトリ]
set -eu
aar=${1:?使い方: sh bindings/java/android/run-aar.sh <zumen-android.aar> [作業ディレクトリ]}
work=${2:-target/android-aar-check}
rm -rf "$work"
mkdir -p "$work/classes" "$work/runtime" "$work/jna"

sh bindings/java/fetch-jna.sh "$work/jna"
unzip -p "$aar" classes.jar > "$work/zumen-classes.jar"
unzip -p "$aar" jni/x86_64/libzumen_abi1.so > "$work/runtime/libzumen_abi1.so"
unzip -p "$work/jna/jna.aar" classes.jar > "$work/jna/jna-android.jar"
unzip -p "$work/jna/jna.aar" jni/x86_64/libjnidispatch.so > "$work/runtime/libjnidispatch.so"

javac --release 17 -encoding UTF-8 \
  -cp "$work/zumen-classes.jar:$work/jna/jna.jar" \
  -d "$work/classes" \
  bindings/java/src/test/java/dev/zumen/*.java
(cd "$work/classes" && jar cf ../conformance-tests.jar dev)

d8="$(ls -d "$ANDROID_HOME"/build-tools/*/ | sort -V | tail -n 1)d8"
"$d8" --release --min-api 31 \
  --output "$work/runtime/classes.zip" \
  "$work/zumen-classes.jar" \
  "$work/conformance-tests.jar" \
  "$work/jna/jna-android.jar"

sh bindings/java/android/run.sh "$work/runtime"
