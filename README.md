# Studydesk

**Download:** [Windows (.exe)](https://github.com/studydeskdev/studydesk-dev/releases/latest/download/studydesk-windows-x86_64.exe) · [Linux (.tar.gz)](https://github.com/studydeskdev/studydesk-dev/releases/latest/download/studydesk-linux-x86_64.tar.gz) · [Download page](docs/index.html)

A calm study planner for one person. Everything stays on your computer.

- **Today:** what is on now and next, today's classes, tasks and exams due soon, focus against your daily goal, and the month's money.
- **Schedule:** weekly classes and one-off exams or deadlines on a week grid. Reminders before each class, and a day and an hour before each exam.
- **Tasks:** a to-do list by subject and due date, grouped into overdue, today, upcoming and no date.
- **Focus:** a pomodoro timer that keeps running in the tray, with a daily goal, a streak and a six-month heatmap.
- **Spending:** expenses by month and category, budgets with progress bars, and CSV export.
- **Notes:** searchable Markdown notes with autosave.

It follows the system's light or dark mode, or one of several themes.

## Your data

Everything lives in one SQLite file in your state folder (`~/.local/state/studydesk` on Linux). Settings shows where it is and can open it.

- A backup is made each day and the last seven are kept, in `backups/` beside the data. **Back up now** makes one by hand.
- **Restore** puts a backup back. What was there is backed up first.
- **Export .ics** writes your classes, exams and dated tasks to a calendar file for a phone or web calendar.

## Keyboard

| Keys | Does |
|---|---|
| Ctrl+1 … Ctrl+6 | Today, Schedule, Tasks, Focus, Spending, Notes |
| Ctrl+, | Settings |
| Ctrl+N | Add on the current page (class, task, expense, note) |
| Ctrl+F | Search notes |
| Space | Start or pause the timer on Focus |

## Build and run

Needs Rust 1.98 or newer (`rustup update stable`).

```sh
cargo run -p studydesk
cargo test --workspace
```

Every tagged release (`v*`) builds both downloads automatically on GitHub.

## Layout

```
crates/core   pure logic: storage, schedule, tasks, focus, reminders,
              spending, notes, backups and the calendar file
crates/app    the window, tray and notifications
dist/         .desktop entry
assets/       icon and the Geist fonts (SIL Open Font License)
```
