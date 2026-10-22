//! Pure logic for Studydesk: storage, schedules, availability, pomodoro and
//! spending. Nothing here draws a window or talks to the network.

pub mod availability;
pub mod dates;
pub mod db;
pub mod notes;
pub mod pomodoro;
pub mod schedule;
pub mod settings;
pub mod spending;

pub use db::Db;
