//! The shared group calendar. Each member publishes their busy times as
//! "Busy" events with no details, tagged with their email so a later sync
//! replaces only their own blocks. Sessions people book are shared events
//! that block everyone.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Local, NaiveDateTime, TimeZone, Utc};
use studydesk_core::availability::{Interval, merge};

use crate::Result;
use crate::api::{BusySpan, Event, Session};

/// How far ahead busy times are published and shown.
pub const WINDOW_DAYS: i64 = 14;
pub const GROUP_PREFIX: &str = "Studydesk: ";

const OWNER_KEY: &str = "studydesk_owner";
const KIND_KEY: &str = "studydesk_kind";
const BUSY_KIND: &str = "busy";
const SESSION_KIND: &str = "session";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub calendar_id: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct SharedSession {
    pub title: String,
    pub owner: String,
    pub interval: Interval,
}

/// Everything one group view needs, for one window.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// Busy times per member email, sessions included.
    pub busy: BTreeMap<String, Vec<Interval>>,
    /// Each member's classes and exams with their titles, for the shared week.
    pub blocks: Vec<SharedBlock>,
    pub sessions: Vec<SharedSession>,
}

#[derive(Clone, Debug)]
pub struct SharedBlock {
    pub owner: String,
    pub title: String,
    pub interval: Interval,
}

/// The window the group is looked at and published for, starting now.
pub fn window(now: NaiveDateTime) -> (NaiveDateTime, NaiveDateTime) {
    (now, now + Duration::days(WINDOW_DAYS))
}

pub fn list_groups(session: &mut Session) -> Result<Vec<Group>> {
    let mut groups: Vec<Group> = session
        .calendars()?
        .into_iter()
        .filter(|entry| entry.summary.starts_with(GROUP_PREFIX))
        .map(|entry| Group {
            name: entry.summary[GROUP_PREFIX.len()..].to_string(),
            calendar_id: entry.id,
        })
        .collect();
    groups.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(groups)
}

/// Creates the group calendar and shares it with each invited email.
pub fn create_group(session: &mut Session, name: &str, invite: &[String]) -> Result<Group> {
    let calendar_id = session.create_calendar(&format!("{GROUP_PREFIX}{name}"))?;
    for email in invite {
        session.share_with(&calendar_id, email)?;
    }
    Ok(Group {
        calendar_id,
        name: name.to_string(),
    })
}

pub fn members(session: &mut Session, calendar_id: &str) -> Result<Vec<String>> {
    let mut emails: Vec<String> = session
        .shared_with(calendar_id)?
        .into_iter()
        .map(|email| email.to_lowercase())
        .collect();
    emails.sort();
    emails.dedup();
    Ok(emails)
}

/// Replaces this member's busy blocks in the group calendar for the window.
/// Returns how many blocks were published.
pub fn publish_busy(
    session: &mut Session,
    calendar_id: &str,
    me: &str,
    items: &[(Interval, String)],
    now: NaiveDateTime,
) -> Result<usize> {
    let (from, to) = window(now);
    let (from_utc, to_utc) = (to_utc(from), to_utc(to));

    for event in session.events(
        calendar_id,
        from_utc,
        to_utc,
        Some((OWNER_KEY, &me.to_lowercase())),
    )? {
        if kind_of(&event) == BUSY_KIND {
            session.delete_event(calendar_id, &event.id)?;
        }
    }

    let mut published = 0;
    for (block, title) in items {
        let (Some(start), Some(end)) = (to_fixed(block.start), to_fixed(block.end)) else {
            continue;
        };
        let props = BTreeMap::from([
            (OWNER_KEY.to_string(), me.to_lowercase()),
            (KIND_KEY.to_string(), BUSY_KIND.to_string()),
        ]);
        let summary = if title.is_empty() {
            "Busy"
        } else {
            title.as_str()
        };
        session.insert_event(calendar_id, summary, start, end, props)?;
        published += 1;
    }
    Ok(published)
}

/// Books a session that blocks everyone in the group.
pub fn create_session(
    session: &mut Session,
    calendar_id: &str,
    me: &str,
    title: &str,
    interval: Interval,
) -> Result<()> {
    let (Some(start), Some(end)) = (to_fixed(interval.start), to_fixed(interval.end)) else {
        return crate::fail("that time does not exist on this clock");
    };
    let props = BTreeMap::from([
        (OWNER_KEY.to_string(), me.to_lowercase()),
        (KIND_KEY.to_string(), SESSION_KIND.to_string()),
    ]);
    session.insert_event(calendar_id, title, start, end, props)
}

/// Reads the group calendar for the window and sorts it into each member's
/// busy times. Sessions go to every member.
pub fn fetch(
    session: &mut Session,
    calendar_id: &str,
    members: &[String],
    now: NaiveDateTime,
) -> Result<Snapshot> {
    let (from, to) = window(now);
    let events = session.events(calendar_id, to_utc(from), to_utc(to), None)?;

    let mut snapshot = Snapshot::default();
    for member in members {
        snapshot.busy.entry(member.clone()).or_default();
    }
    for event in &events {
        let Some(interval) = interval_of(event) else {
            continue;
        };
        let owner = owner_of(event);
        match kind_of(event) {
            BUSY_KIND => {
                snapshot.blocks.push(SharedBlock {
                    owner: owner.clone(),
                    title: event.summary.clone(),
                    interval,
                });
                snapshot.busy.entry(owner).or_default().push(interval);
            }
            _ => snapshot.sessions.push(SharedSession {
                title: event.summary.clone(),
                owner,
                interval,
            }),
        }
    }
    for session_block in snapshot.sessions.clone() {
        for times in snapshot.busy.values_mut() {
            times.push(session_block.interval);
        }
    }
    for times in snapshot.busy.values_mut() {
        *times = merge(std::mem::take(times));
    }
    Ok(snapshot)
}

/// The owner's busy times from their own primary calendar, as local times.
pub fn primary_busy(session: &mut Session, now: NaiveDateTime) -> Result<Vec<Interval>> {
    let (from, to) = window(now);
    let spans: Vec<BusySpan> = session.busy("primary", to_utc(from), to_utc(to))?;
    Ok(spans
        .into_iter()
        .filter_map(|span| {
            Interval::new(
                span.start.with_timezone(&Local).naive_local(),
                span.end.with_timezone(&Local).naive_local(),
            )
        })
        .collect())
}

/// Emails compare case-insensitively, so the owner tag is stored lowercase.
fn owner_of(event: &Event) -> String {
    event
        .extended_properties
        .as_ref()
        .and_then(|props| props.private.get(OWNER_KEY).cloned())
        .unwrap_or_default()
        .to_lowercase()
}

fn kind_of(event: &Event) -> &str {
    event
        .extended_properties
        .as_ref()
        .and_then(|props| props.private.get(KIND_KEY))
        .map_or(BUSY_KIND, String::as_str)
}

/// Timed events give exact times. All-day events block their whole days.
fn interval_of(event: &Event) -> Option<Interval> {
    if let (Some(start), Some(end)) = (&event.start.date_time, &event.end.date_time) {
        return Interval::new(
            start.with_timezone(&Local).naive_local(),
            end.with_timezone(&Local).naive_local(),
        );
    }
    let (start, end) = (event.start.date?, event.end.date?);
    Interval::new(start.and_hms_opt(0, 0, 0)?, end.and_hms_opt(0, 0, 0)?)
}

fn to_utc(local: NaiveDateTime) -> DateTime<Utc> {
    Local.from_local_datetime(&local).earliest().map_or_else(
        || Utc.from_utc_datetime(&local),
        |time| time.with_timezone(&Utc),
    )
}

fn to_fixed(local: NaiveDateTime) -> Option<DateTime<chrono::FixedOffset>> {
    Local
        .from_local_datetime(&local)
        .earliest()
        .map(|time| time.fixed_offset())
}
