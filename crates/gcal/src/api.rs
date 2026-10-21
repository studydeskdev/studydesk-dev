//! A small Google Calendar v3 client. Blocking calls, so the app runs them on
//! a worker thread and never on the UI thread.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use reqwest::Method;
use reqwest::blocking::{Client as Http, RequestBuilder};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::auth::{self, Client as OAuthClient};
use crate::{Result, fail};

const API: &str = "https://www.googleapis.com/calendar/v3";
/// Refresh this long before the token expires, so a slow call does not fail.
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

pub struct Session {
    oauth: OAuthClient,
    refresh: String,
    access: String,
    expires_at: Instant,
    http: Http,
}

#[derive(Deserialize)]
pub struct CalendarEntry {
    pub id: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub primary: bool,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: String,
    #[serde(default)]
    pub summary: String,
    pub start: When,
    pub end: When,
    #[serde(default)]
    pub extended_properties: Option<ExtendedProperties>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct When {
    /// Timed events carry this.
    #[serde(default)]
    pub date_time: Option<DateTime<FixedOffset>>,
    /// All-day events carry this instead.
    #[serde(default)]
    pub date: Option<NaiveDate>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct ExtendedProperties {
    #[serde(default)]
    pub private: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    #[serde(default = "Vec::new")]
    items: Vec<T>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct AclRule {
    scope: AclScope,
}

#[derive(Deserialize)]
struct AclScope {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    value: String,
}

#[derive(Deserialize)]
struct CreatedCalendar {
    id: String,
}

#[derive(Deserialize)]
struct FreeBusyResponse {
    calendars: BTreeMap<String, FreeBusyCalendar>,
}

#[derive(Deserialize)]
struct FreeBusyCalendar {
    #[serde(default)]
    busy: Vec<BusySpan>,
}

#[derive(Deserialize)]
pub struct BusySpan {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl Session {
    pub fn new(oauth: OAuthClient, refresh: String) -> Self {
        Self {
            oauth,
            refresh,
            access: String::new(),
            expires_at: Instant::now(),
            http: Http::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .expect("a plain HTTP client builds"),
        }
    }

    /// The refresh token, which may have changed if Google issued a new one.
    pub fn refresh_token(&self) -> &str {
        &self.refresh
    }

    fn bearer(&mut self) -> Result<String> {
        if Instant::now() + EXPIRY_MARGIN >= self.expires_at {
            let tokens = auth::refresh(&self.oauth, &self.refresh)?;
            self.access = tokens.access;
            self.expires_at = tokens.expires_at;
            if let Some(refresh) = tokens.refresh {
                self.refresh = refresh;
            }
        }
        Ok(format!("Bearer {}", self.access))
    }

    fn request(&mut self, method: Method, path: &str) -> Result<RequestBuilder> {
        let auth = self.bearer()?;
        Ok(self
            .http
            .request(method, format!("{API}{path}"))
            .header(reqwest::header::AUTHORIZATION, auth))
    }

    fn send<T: DeserializeOwned>(&mut self, request: RequestBuilder) -> Result<T> {
        let response = request.send()?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().unwrap_or_default();
            return fail(format!("Google Calendar returned {status}: {body}"));
        }
        Ok(response.json()?)
    }

    fn send_no_content(&mut self, request: RequestBuilder) -> Result<()> {
        let response = request.send()?;
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let body = response.text().unwrap_or_default();
        fail(format!("Google Calendar returned {status}: {body}"))
    }

    /// Every calendar in the user's list, following pages.
    pub fn calendars(&mut self) -> Result<Vec<CalendarEntry>> {
        let mut all = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let mut request = self.request(Method::GET, "/users/me/calendarList")?;
            if let Some(token) = &token {
                request = request.query(&[("pageToken", token)]);
            }
            let page: Page<CalendarEntry> = self.send(request)?;
            all.extend(page.items);
            match page.next_page_token {
                Some(next) => token = Some(next),
                None => return Ok(all),
            }
        }
    }

    pub fn create_calendar(&mut self, summary: &str) -> Result<String> {
        let body = serde_json::json!({ "summary": summary });
        let request = self.request(Method::POST, "/calendars")?.json(&body);
        let created: CreatedCalendar = self.send(request)?;
        Ok(created.id)
    }

    /// The emails the calendar is shared with, owner included.
    pub fn shared_with(&mut self, calendar_id: &str) -> Result<Vec<String>> {
        let request = self.request(Method::GET, &format!("/calendars/{calendar_id}/acl"))?;
        let page: Page<AclRule> = self.send(request)?;
        Ok(page
            .items
            .into_iter()
            .filter(|rule| rule.scope.kind == "user")
            .map(|rule| rule.scope.value)
            .collect())
    }

    /// Lets `email` add and change events on the calendar.
    pub fn share_with(&mut self, calendar_id: &str, email: &str) -> Result<()> {
        let body = serde_json::json!({
            "role": "writer",
            "scope": { "type": "user", "value": email },
        });
        let request = self
            .request(Method::POST, &format!("/calendars/{calendar_id}/acl"))?
            .json(&body);
        let _: serde_json::Value = self.send(request)?;
        Ok(())
    }

    /// Busy spans on one calendar between two instants.
    pub fn busy(
        &mut self,
        calendar_id: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<BusySpan>> {
        let body = serde_json::json!({
            "timeMin": from.to_rfc3339(),
            "timeMax": to.to_rfc3339(),
            "items": [{ "id": calendar_id }],
        });
        let request = self.request(Method::POST, "/freeBusy")?.json(&body);
        let response: FreeBusyResponse = self.send(request)?;
        Ok(response
            .calendars
            .into_values()
            .flat_map(|calendar| calendar.busy)
            .collect())
    }

    /// Events between two instants, with recurring events expanded, following
    /// pages. `private` filters to events carrying a private property.
    pub fn events(
        &mut self,
        calendar_id: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        private: Option<(&str, &str)>,
    ) -> Result<Vec<Event>> {
        let mut all = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let mut query: Vec<(&str, String)> = vec![
                ("timeMin", from.to_rfc3339()),
                ("timeMax", to.to_rfc3339()),
                ("singleEvents", "true".into()),
                ("maxResults", "2500".into()),
            ];
            if let Some((key, value)) = private {
                query.push(("privateExtendedProperty", format!("{key}={value}")));
            }
            if let Some(token) = &token {
                query.push(("pageToken", token.clone()));
            }
            let request = self
                .request(Method::GET, &format!("/calendars/{calendar_id}/events"))?
                .query(&query);
            let page: Page<Event> = self.send(request)?;
            all.extend(page.items);
            match page.next_page_token {
                Some(next) => token = Some(next),
                None => return Ok(all),
            }
        }
    }

    pub fn insert_event(
        &mut self,
        calendar_id: &str,
        summary: &str,
        start: DateTime<FixedOffset>,
        end: DateTime<FixedOffset>,
        private: BTreeMap<String, String>,
    ) -> Result<()> {
        let body = serde_json::json!({
            "summary": summary,
            "start": { "dateTime": start.to_rfc3339() },
            "end": { "dateTime": end.to_rfc3339() },
            "transparency": "opaque",
            "extendedProperties": { "private": private },
        });
        let request = self
            .request(Method::POST, &format!("/calendars/{calendar_id}/events"))?
            .json(&body);
        let _: serde_json::Value = self.send(request)?;
        Ok(())
    }

    pub fn delete_event(&mut self, calendar_id: &str, event_id: &str) -> Result<()> {
        let request = self.request(
            Method::DELETE,
            &format!("/calendars/{calendar_id}/events/{event_id}"),
        )?;
        self.send_no_content(request)
    }
}
