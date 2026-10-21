//! Runs every Google call on one background thread. The UI sends a `Job`
//! and reads the `Reply` on a later frame, so a slow network never stalls
//! drawing.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use fastframe_shell::Waker;
use gcal::api::Session;
use gcal::auth::{self, Client};
use gcal::sync::{self, Group, Snapshot};
use studydesk_core::availability::{Interval, merge};

pub enum Job {
    SignIn,
    SignOut,
    Restore,
    LoadGroups,
    CreateGroup {
        name: String,
        invite: Vec<String>,
    },
    Load {
        calendar_id: String,
    },
    Publish {
        calendar_id: String,
        schedule: Vec<(Interval, String)>,
    },
    Book {
        calendar_id: String,
        title: String,
        interval: Interval,
    },
    Invite {
        calendar_id: String,
        emails: Vec<String>,
    },
}

pub enum Reply {
    SignedIn {
        email: String,
    },
    SignedOut,
    Groups(Vec<Group>),
    Loaded {
        calendar_id: String,
        members: Vec<String>,
        snapshot: Snapshot,
    },
    Published {
        calendar_id: String,
        blocks: usize,
    },
    Invited {
        calendar_id: String,
        count: usize,
    },
    Booked {
        calendar_id: String,
    },
    Failed(String),
}

pub struct Handle {
    jobs: Sender<Job>,
    pub replies: Receiver<Reply>,
}

impl Handle {
    pub fn send(&self, job: Job) {
        // The worker lives as long as the process, so a send only fails while
        // shutting down, when nobody is left to read a reply.
        let _ = self.jobs.send(job);
    }
}

/// Starts the worker. `client` is `None` until `google.json` exists, and
/// `refresh` is the stored sign-in, if any.
pub fn spawn(client: Option<Client>, refresh: Option<String>, waker: Waker) -> Handle {
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let (reply_tx, reply_rx) = mpsc::channel::<Reply>();
    thread::Builder::new()
        .name("google".into())
        .spawn(move || {
            let mut worker = Worker {
                session: None,
                client,
                email: None,
            };
            if let (Some(client), Some(refresh)) = (worker.client.clone(), refresh) {
                worker.session = Some(Session::new(client, refresh));
            }
            while let Ok(job) = job_rx.recv() {
                let reply = worker
                    .run(job)
                    .unwrap_or_else(|error| Reply::Failed(error.to_string()));
                if reply_tx.send(reply).is_err() {
                    break;
                }
                waker.wake();
            }
        })
        .expect("the Google worker thread starts");
    Handle {
        jobs: job_tx,
        replies: reply_rx,
    }
}

struct Worker {
    session: Option<Session>,
    client: Option<Client>,
    email: Option<String>,
}

impl Worker {
    fn run(&mut self, job: Job) -> gcal::Result<Reply> {
        match job {
            Job::SignIn => {
                let Some(client) = self.client.clone() else {
                    return gcal::fail(
                        "Google sign-in is not set up: add client_id and client_secret to google.json in the config folder",
                    );
                };
                let tokens = auth::sign_in(&client)?;
                let Some(refresh) = tokens.refresh else {
                    return gcal::fail(
                        "Google did not return a refresh token; try signing in again",
                    );
                };
                auth::store_refresh_token(&refresh)?;
                self.session = Some(Session::new(client, refresh));
                self.email_reply()
            }
            Job::Restore => match self.session {
                Some(_) => self.email_reply(),
                None => Ok(Reply::SignedOut),
            },
            Job::SignOut => {
                auth::forget_refresh_token()?;
                self.session = None;
                self.email = None;
                Ok(Reply::SignedOut)
            }
            Job::LoadGroups => {
                let groups = sync::list_groups(self.session()?)?;
                Ok(Reply::Groups(groups))
            }
            Job::Invite {
                calendar_id,
                emails,
            } => {
                let session = self.session()?;
                for email in &emails {
                    session.share_with(&calendar_id, email)?;
                }
                Ok(Reply::Invited {
                    calendar_id,
                    count: emails.len(),
                })
            }
            Job::CreateGroup { name, invite } => {
                sync::create_group(self.session()?, &name, &invite)?;
                Ok(Reply::Groups(sync::list_groups(self.session()?)?))
            }
            Job::Load { calendar_id } => {
                let now = chrono::Local::now().naive_local();
                let session = self.session()?;
                let members = sync::members(session, &calendar_id)?;
                let snapshot = sync::fetch(session, &calendar_id, &members, now)?;
                Ok(Reply::Loaded {
                    calendar_id,
                    members,
                    snapshot,
                })
            }
            Job::Publish {
                calendar_id,
                schedule,
            } => {
                let now = chrono::Local::now().naive_local();
                let me = self.email.clone().unwrap_or_default();
                let session = self.session()?;
                // Classes and exams keep their names; other calendar time is just "Busy".
                let mut items = schedule;
                items.extend(
                    merge(sync::primary_busy(session, now)?)
                        .into_iter()
                        .map(|interval| (interval, String::new())),
                );
                let blocks = sync::publish_busy(session, &calendar_id, &me, &items, now)?;
                Ok(Reply::Published {
                    calendar_id,
                    blocks,
                })
            }
            Job::Book {
                calendar_id,
                title,
                interval,
            } => {
                let me = self.email.clone().unwrap_or_default();
                sync::create_session(self.session()?, &calendar_id, &me, &title, interval)?;
                Ok(Reply::Booked { calendar_id })
            }
        }
    }

    fn session(&mut self) -> gcal::Result<&mut Session> {
        match self.session.as_mut() {
            Some(session) => Ok(session),
            None => gcal::fail("Sign in to Google first"),
        }
    }

    /// Looks up the signed-in account's address: the id of its primary
    /// calendar.
    fn email_reply(&mut self) -> gcal::Result<Reply> {
        let session = self.session()?;
        let primary = session
            .calendars()?
            .into_iter()
            .find(|entry| entry.primary)
            .map(|entry| entry.id);
        let Some(email) = primary else {
            return gcal::fail("Google did not say which calendar is primary");
        };
        self.email = Some(email.clone());
        Ok(Reply::SignedIn { email })
    }
}
