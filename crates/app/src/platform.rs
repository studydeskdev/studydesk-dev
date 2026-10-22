//! The pieces that talk to the desktop: the tray item, notifications and
//! the tray icon.

use fastframe_notifications::{App as NotifyApp, Client, Notification, Sound};
use fastframe_shell::Waker;
use fastframe_tray::{Config, MenuItem, Tray};

const TRAY_BLUE: [u8; 3] = [0x4f, 0x7c, 0xac];

/// A filled circle, drawn in code so the binary carries no image file.
fn tray_icon(size: usize) -> Vec<u8> {
    let radius = size as f32 / 2.0;
    let mut pixels = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - radius;
            let dy = y as f32 + 0.5 - radius;
            if dx * dx + dy * dy <= (radius - 1.0) * (radius - 1.0) {
                let offset = (y * size + x) * 4;
                pixels[offset..offset + 3].copy_from_slice(&TRAY_BLUE);
                pixels[offset + 3] = 255;
            }
        }
    }
    pixels
}

pub fn spawn_tray(waker: Waker) -> Option<Tray> {
    let config = Config {
        id: "studydesk",
        title: "Studydesk".into(),
        icon: tray_icon,
        template_icon: None,
        themed_icon: false,
        menu: vec![
            MenuItem::action("show", "Show Studydesk"),
            MenuItem::action("focus", "Start focus"),
            MenuItem::Separator,
            MenuItem::action("quit", "Quit"),
        ],
    };
    Tray::spawn(config, move || waker.wake())
}

pub fn notifier() -> Option<Client> {
    let app = NotifyApp::new("dev.studydesk.Studydesk", "Studydesk").desktop_entry("studydesk");
    Client::new(app).ok()
}

/// Opens a folder in the desktop's file manager.
pub fn open_folder(path: &std::path::Path) -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = std::process::Command::new(program).arg(path).spawn()?;
    // Reap it when it exits, without holding anything up.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Shows a notification with the default sound. `None` when the desktop has
/// no notification service, in which case nothing is shown.
pub fn notify(client: Option<&Client>, title: &str, body: &str) {
    if let Some(client) = client {
        let _ = client.show(Notification::new(title).body(body).sound(Sound::Default));
    }
}
