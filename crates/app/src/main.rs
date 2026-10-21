use fastframe_fonts::FontSetup;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Studydesk")
            .with_inner_size([1100.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Studydesk",
        options,
        Box::new(|cc| {
            // Inter plus system fonts, hinted and antialiased like the desktop.
            let mut fonts = FontSetup::default().definitions();
            fastframe_text::detect().apply_to(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(StudydeskApp))
        }),
    )
}

struct StudydeskApp;

impl eframe::App for StudydeskApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Studydesk");
            ui.label("Milestone 1: skeleton");
        });
    }
}
