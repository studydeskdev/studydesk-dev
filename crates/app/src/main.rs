//! Studydesk: a calm study planner for one person. A focus timer, the weekly
//! schedule, tasks, spending and notes, all kept on this computer.

mod kit;
mod motion;
mod platform;
mod state;
mod tabs;
mod theme;
mod views;
mod widgets;
mod window;

use fastframe_dirs::App as DirsApp;
use fastframe_fonts::FontSetup;
use fastframe_instance::{Claim, Slot};
use fastframe_shell::{Shell, Waker};
use studydesk_core::Db;

const APP_ID: &str = "dev.studydesk.Studydesk";
const DIRS: DirsApp = DirsApp::new("studydesk", "dev", "studydesk", "Studydesk");

fn main() -> eframe::Result {
    // Log to the terminal, so problems are visible.
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Info)
        .parse_default_env()
        .init();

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
    let tray = platform::spawn_tray(waker.clone());
    let state = match state::AppState::new(db, dirs, inbox, tray) {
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
                // Geist and Geist Mono plus system fonts, hinted and
                // antialiased like the desktop.
                let mut fonts = FontSetup::default()
                    .monospace(theme::geist_mono())
                    .definitions();
                theme::geist_fonts(&mut fonts);
                fastframe_text::detect().apply_to(&mut fonts);
                cc.egui_ctx.set_fonts(fonts);
                theme::apply(&cc.egui_ctx);
                Ok(Box::new(window::Window::new(lease.take(&cc.egui_ctx))))
            }),
        )
    })?;
    Ok(())
}
