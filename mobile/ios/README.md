# Studydesk for iOS (on hold)

A SwiftUI app on the same Rust core as the desktop and Android apps. It is
**written but has never been compiled**: iOS builds need a Mac with Xcode,
and GitHub's macOS runners were not available for this private repository.
Expect a round of compile fixes the first time it is built.

## What is here

- `Studydesk/` – the app: Today, Schedule, Tasks, Focus (with the heatmap),
  and Spending, Notes and Settings under More, in the desktop's Apple and
  Vercel look with Geist.
- `build-rust.sh` – builds the core (`crates/mobile`) for iPhone and the
  simulator, writes its Swift bindings with UniFFI, and packs both into
  `StudydeskCore.xcframework`.
- `project.yml` – the Xcode project, for [XcodeGen](https://github.com/yonaskolb/XcodeGen).
- `Fonts/` – Geist and Geist Mono.

The timer and reminders are scheduled ahead as local notifications, since
iOS cannot wake the app on an alarm; reminders walk forward with the core's
`next_reminder_check`.

## Building on a Mac

```sh
brew install xcodegen
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
mobile/ios/build-rust.sh
cd mobile/ios && xcodegen generate && open Studydesk.xcodeproj
```

Running on an iPhone needs an Apple ID in Xcode (apps last 7 days) or the
Apple Developer Program (a year, and TestFlight).

## Building in CI

This was the job in `.github/workflows/mobile.yml`, taken out while iOS is
on hold. It needs macOS runners, which cost ten times Linux minutes on a
private repository.

```yaml
  ios:
    runs-on: macos-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: aarch64-apple-ios, aarch64-apple-ios-sim
      - uses: Swatinem/rust-cache@v2
        with:
          key: ios
      - name: XcodeGen
        run: brew install xcodegen
      - name: Build the shared core
        run: mobile/ios/build-rust.sh
      - name: Build the app for the simulator
        working-directory: mobile/ios
        run: |
          set -o pipefail
          xcodegen generate
          xcodebuild build \
            -project Studydesk.xcodeproj \
            -scheme Studydesk \
            -destination "generic/platform=iOS Simulator" \
            CODE_SIGNING_ALLOWED=NO \
            | tail -n 80
```
