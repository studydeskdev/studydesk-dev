#!/bin/sh
# Builds the shared Rust core for iPhone and the iPhone simulator, writes its
# Swift bindings, and packs both into StudydeskCore.xcframework. Run on a Mac
# with Xcode and rustup; Xcode's build runs it too.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
workspace=$(cd "$here/../.." && pwd)
cd "$workspace"

rustup target add aarch64-apple-ios aarch64-apple-ios-sim >/dev/null
for target in aarch64-apple-ios aarch64-apple-ios-sim; do
    cargo build -p studydesk-mobile --lib --profile mobile --target "$target"
done

# The bindings are read from a library built for this Mac.
cargo build -p studydesk-mobile --lib
generated="$here/generated"
rm -rf "$generated" && mkdir -p "$generated/headers"
cargo run -q -p studydesk-mobile --bin uniffi-bindgen -- generate \
    --library target/debug/libstudydesk_mobile.dylib \
    --language swift --out-dir "$generated"
mv "$generated/StudydeskCoreFFI.h" "$generated/headers/"
mv "$generated/StudydeskCoreFFI.modulemap" "$generated/headers/module.modulemap"

rm -rf "$here/StudydeskCore.xcframework"
xcodebuild -create-xcframework \
    -library target/aarch64-apple-ios/mobile/libstudydesk_mobile.a -headers "$generated/headers" \
    -library target/aarch64-apple-ios-sim/mobile/libstudydesk_mobile.a -headers "$generated/headers" \
    -output "$here/StudydeskCore.xcframework"
