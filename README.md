# Studydesk

**Download:** [Windows (.zip)](https://github.com/markokolakbeep/studydesk-dev/releases/latest/download/studydesk-windows-x86_64.zip) · [Linux (.tar.gz)](https://github.com/markokolakbeep/studydesk-dev/releases/latest/download/studydesk-linux-x86_64.tar.gz) · [Download page](docs/index.html)

Every tagged release (`v*`) builds both downloads automatically on GitHub.

A native desktop app for students, for Linux and Windows. It is written in Rust with egui and the [fastframe](https://fastframe.dev) crates.

- **Groups:** a shared Google Calendar per study group. Each member publishes only their busy times, with no titles, and the app shows when everyone is free. Booked sessions block everyone.
- **Pomodoro:** focus and break timer that keeps running in the tray, with notifications and history per subject.
- **Schedule:** weekly classes and one-off exams or deadlines, with a week view. Class reminders fire five minutes before they start.
- **Spending:** monthly expenses by category, budgets with progress bars, a chart and CSV export.
- **Notes:** searchable notes with autosave and a Markdown preview.

Everything personal lives in a local SQLite database and works offline. Only the group calendar uses the network.

## Build and run

Needs Rust 1.98 or newer (`rustup update stable`).

```sh
cargo run -p studydesk
cargo test --workspace
```

## Connecting Google (groups)

Groups need a Google OAuth client. You create it once:

1. In [Google Cloud Console](https://console.cloud.google.com/), create a project and enable the **Google Calendar API**.
2. Under *APIs & Services → OAuth consent screen*, set up the app as *External* and add your own Google account plus each group member as a **test user**. While the app is unverified, only test users can sign in.
3. Under *Credentials*, create an **OAuth client ID** of type **Desktop app**.
4. Save its ID and secret to `google.json` in Studydesk's config folder:

   ```json
   { "client_id": "1234-abc.apps.googleusercontent.com", "client_secret": "GOCSPX-..." }
   ```

   *Settings* shows the exact config folder when the file is missing, so use that path.

5. Open *Settings → Connect Google*. The refresh token is kept in the system keyring (Secret Service on Linux, Credential Manager on Windows).

Do not commit `google.json`. The `.gitignore` excludes it.

## Packaging

CI (`.github/workflows/ci.yml`) runs format, clippy and tests on Linux and Windows, then uploads a Linux `.tar.gz` (binary, `.desktop` entry and icon) and a Windows `.zip`.

## Layout

```
crates/core   pure logic: storage, schedules, availability, pomodoro, spending, notes
crates/gcal   Google OAuth (PKCE over loopback), Calendar API, group sync
crates/app    the eframe window, tray, notifications, and the Google worker thread
dist/         .desktop entry
assets/       icon
```
