//! Eased motion for the interface. Every animated value is a tween kept in
//! egui's memory: it starts from wherever the value was when its target
//! changed, so interrupting an animation never makes it jump.

use egui::{Color32, Id, Ui};

/// Smooth start and smooth stop. The default for most movement.
pub fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Fast start, gentle landing.
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Overshoots its target and settles back: the springy, bouncing feel.
pub fn ease_out_back(t: f32) -> f32 {
    const C1: f32 = 1.2;
    const C3: f32 = C1 + 1.0;
    1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
}

#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    to: f32,
    start: f64,
    duration: f32,
}

impl Tween {
    fn sample(&self, now: f64, ease: fn(f32) -> f32) -> f32 {
        let t = ((now - self.start) as f32 / self.duration).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * ease(t)
    }

    fn running(&self, now: f64) -> bool {
        now < self.start + f64::from(self.duration)
    }
}

/// Moves a value towards `target`. When the target changes mid-flight the
/// animation restarts from the current value, so it never jumps.
pub fn tween(ui: &Ui, id: Id, target: f32, duration: f32, ease: fn(f32) -> f32) -> f32 {
    let now = ui.input(|input| input.time);
    let mut state = ui.data(|data| data.get_temp::<Tween>(id)).unwrap_or(Tween {
        from: target,
        to: target,
        start: now,
        duration,
    });
    if (state.to - target).abs() > f32::EPSILON {
        let current = state.sample(now, ease);
        state = Tween {
            from: current,
            to: target,
            start: now,
            duration,
        };
    }
    let value = state.sample(now, ease);
    if state.running(now) {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|data| data.insert_temp(id, state));
    value
}

/// Starts a 0-to-1 entrance that plays once from now.
pub fn restart(ui: &Ui, id: Id, duration: f32) {
    let now = ui.input(|input| input.time);
    ui.data_mut(|data| {
        data.insert_temp(
            id,
            Tween {
                from: 0.0,
                to: 1.0,
                start: now,
                duration,
            },
        );
    });
}

/// Where an entrance started with [`restart`] has got to, eased. Before any
/// restart, the entrance counts as finished.
pub fn entrance(ui: &Ui, id: Id, ease: fn(f32) -> f32) -> f32 {
    let now = ui.input(|input| input.time);
    match ui.data(|data| data.get_temp::<Tween>(id)) {
        Some(state) => {
            if state.running(now) {
                ui.ctx().request_repaint();
            }
            state.sample(now, ease)
        }
        None => 1.0,
    }
}

/// Blends two colours. `t` is 0 for `a` and 1 for `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
        channel(a.a(), b.a()),
    )
}
