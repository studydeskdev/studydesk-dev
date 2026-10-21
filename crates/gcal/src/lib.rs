//! Google Calendar for Studydesk: signing in, the calendar API, and the
//! shared group calendar that carries each member's busy times.

pub mod api;
pub mod auth;
pub mod sync;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(message.into().into())
}
