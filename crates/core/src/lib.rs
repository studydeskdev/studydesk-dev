//! Pure logic for Studydesk: storage, the schedule, focus sessions, tasks,
//! spending and notes. Nothing here draws a window or talks to the network.

pub mod availability;
pub mod backup;
pub mod dates;
pub mod db;
pub mod ics;
pub mod notes;
pub mod pomodoro;
pub mod reminders;
pub mod schedule;
pub mod settings;
pub mod spending;
pub mod tasks;

pub use db::Db;
