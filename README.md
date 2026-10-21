# Studydesk

**Download:** [Windows (.exe)](https://github.com/studydeskdev/studydesk-dev/releases/latest/download/studydesk-windows-x86_64.exe) · [Linux (.tar.gz)](https://github.com/studydeskdev/studydesk-dev/releases/latest/download/studydesk-linux-x86_64.tar.gz) · [Download page](docs/index.html)

A calm study planner for one person: a focus timer, your weekly schedule, spending, and notes. Everything stays on your computer.

- **Focus:** a pomodoro timer that keeps running in the tray, with notifications and history per subject.
- **Schedule:** weekly classes and one-off exams or deadlines, with a week view and a reminder five minutes before each class.
- **Spending:** expenses by month and category, budgets with progress bars, and CSV export.
- **Notes:** searchable notes with autosave and a Markdown preview.

## Build and run

Needs Rust 1.98 or newer (`rustup update stable`).

```sh
cargo run -p studydesk
cargo test --workspace
```

Every tagged release (`v*`) builds both downloads automatically on GitHub.

## Layout

```
crates/core   pure logic: storage, schedules, pomodoro, spending, notes
crates/app    the window, tray, notifications
dist/         .desktop entry
assets/       icon
```
