//! Studydesk: a shared availability calendar for study groups, plus the
//! personal tools a student uses every day.

mod google;
mod kit;
mod motion;
mod platform;
mod state;
mod tabs;
mod theme;
mod views;
mod widgets;
mod window;

use std::path::Path;

use fastframe_dirs::App as DirsApp;
use fastframe_fonts::FontSetup;
use fastframe_instance::{Claim, Slot};
use fastframe_shell::{Shell, Waker};
use gcal::auth::Client as OAuthClient;
use studydesk_core::Db;

const APP_ID: &str = "dev.studydesk.Studydesk";
const DIRS: DirsApp = DirsApp::new("studydesk", "dev", "studydesk", "Studydesk");

fn main() -> eframe::Result {
    env_logger::init();

    let found = DIRS.discover(|_, _| Ok(()));
    let Some(dirs) = found.dirs else {
        eprintln!("Studydesk needs a home folder to keep its data in.");
        return Ok(());
    };
    for folder in [&dirs.config, &dirs.state, &dirs.cache] {
        if let Err(error) = std::fs::create_dir_all(folder) {
            eprintln!("Could not create {}: {error}", folder.display());
            return Ok(());
        }
    }

    // One running copy per user: a second launch shows the first one's window.
    let inbox = state::Inbox::default();
    let waker = Waker::default();
    let slot = match DIRS.portable().instance_scope() {
        Some(scope) => Slot::new(APP_ID).scoped(&scope),
        None => Slot::new(APP_ID),
    };
    let (handler_inbox, handler_waker) = (inbox.clone(), waker.clone());
    let _guard = match slot.claim("show", move |request| {
        handler_inbox.push(request.to_string());
        handler_waker.wake();
        Some("shown".to_string())
    }) {
        Claim::First(guard) => guard,
        Claim::Running(_) | Claim::Declined | Claim::Unanswered => return Ok(()),
    };

    let db = match Db::open(&dirs.state.join("studydesk.sqlite")) {
        Ok(db) => db,
        Err(error) => {
            eprintln!("Could not open the database: {error}");
            return Ok(());
        }
    };
    let client = load_google_client(&dirs.config.join("google.json"));
    let state = match state::AppState::new(db, dirs, inbox, waker.clone(), client) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("Could not load Studydesk's data: {error}");
            return Ok(());
        }
    };

    Shell::new(state, &waker).run(|lease| {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("Studydesk")
                .with_app_id("studydesk")
                .with_inner_size([1180.0, 760.0])
                .with_min_inner_size([760.0, 480.0]),
            ..Default::default()
        };
        eframe::run_native(
            "Studydesk",
            options,
            Box::new(move |cc| {
                // Inter plus system fonts, hinted and antialiased like the desktop.
                let mut fonts = FontSetup::default().definitions();
                fastframe_text::detect().apply_to(&mut fonts);
                cc.egui_ctx.set_fonts(fonts);
                theme::apply(&cc.egui_ctx);
                Ok(Box::new(window::Window::new(lease.take(&cc.egui_ctx))))
            }),
        )
    })?;
    Ok(())
}

/// Reads the OAuth client from `google.json`: `{"client_id": ..., "client_secret": ...}`.
fn load_google_client(path: &Path) -> Option<OAuthClient> {
    // A google.json file wins, so developers can use their own client.
    if let Some(client) = read_google_json(path) {
        return Some(client);
    }
    // Otherwise use the client built into the release, from CI secrets.
    match (EMBEDDED_CLIENT_ID, EMBEDDED_CLIENT_SECRET) {
        (Some(id), Some(secret)) => Some(OAuthClient {
            id: id.to_string(),
            secret: secret.to_string(),
        }),
        _ => None,
    }
}

const EMBEDDED_CLIENT_ID: Option<&str> = option_env!("STUDYDESK_GOOGLE_CLIENT_ID");
const EMBEDDED_CLIENT_SECRET: Option<&str> = option_env!("STUDYDESK_GOOGLE_CLIENT_SECRET");

fn read_google_json(path: &Path) -> Option<OAuthClient> {
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    Some(OAuthClient {
        id: value["client_id"].as_str()?.to_string(),
        secret: value["client_secret"].as_str()?.to_string(),
    })
}
