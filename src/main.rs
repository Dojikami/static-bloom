#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use macroquad::prelude::*;
use static_bloom::{
    art, audio, data,
    game::{self, Input, Phase, MAX_FRAME_TIME, STEP},
    sim, ui,
};
use ui::{key, App, Screen};
mod icon;
use icon::icon;
fn config() -> macroquad::conf::Conf {
    art::config(Conf {
        window_title: "Static Bloom".into(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        fullscreen: ui::fullscreen(),
        window_resizable: true,
        icon: Some(miniquad::conf::Icon {
            small: icon(16),
            medium: icon(32),
            big: icon(64),
        }),
        ..Default::default()
    })
}
#[cfg(windows)]
fn focused() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> isize;
        fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
    }
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
    }
    pid == std::process::id()
}
#[cfg(not(windows))]
fn focused() -> bool {
    true
}
fn tour_state(g: &mut App, i: usize) {
    g.screen = Screen::Run;
    g.cursor = 0;
    match i {
        0 => g.screen = Screen::Home,
        1 => g.screen = Screen::Pick,
        2 => g.screen = Screen::Chips,
        3 => g.screen = Screen::Guide,
        4..=9 => {
            let w = [1, 1, 1, 4, 8, 12][i - 4];
            let phase = match i {
                5 => Phase::Level,
                6 => Phase::Market,
                _ => Phase::Fight,
            };
            for _ in 0..34000 {
                if g.s.wave == w
                    && g.s.phase == phase
                    && (phase != Phase::Fight || g.s.timer > if w == 1 { 7. } else { 5. })
                {
                    break;
                }
                if matches!(g.s.phase, Phase::Lost | Phase::Won) {
                    break;
                }
                sim::drive(&mut g.s, 0)
            }
        }
        12 => {
            g.s = game::Run::new(1, 0, 0, 19, false);
            for _ in 0..30000 {
                if g.s.phase == Phase::Core && g.s.wave == 8 {
                    break;
                }
                sim::drive(&mut g.s, 1)
            }
        }
        13 => {
            g.s = game::Run::new(2, 1, 0, 1, false);
            for _ in 0..30000 {
                if g.s.phase == Phase::Fight
                    && g.s.wave == 6
                    && g.s.timer > 12.
                    && g.s.fx.iter().any(|f| f.k == 3)
                {
                    break;
                }
                sim::drive(&mut g.s, 2);
            }
        }
        14..=17 => {
            if i == 14 {
                g.s = game::Run::new(0, 0, 0, 42, false)
            }
            let (phase, at) = match i {
                14 => (Phase::Ready, 74),
                15 => (Phase::Clear, 17),
                16 => (Phase::Clear, 84),
                _ => (Phase::Ready, 140),
            };
            for _ in 0..4000 {
                if g.s.phase == phase && g.s.transition >= at {
                    break;
                }
                sim::drive(&mut g.s, 0)
            }
        }
        18 => {
            g.s = game::Run::new(0, 0, 0, 42, false);
            for _ in 0..44000 {
                if g.s.phase == Phase::Clear && g.s.wave == 12 && g.s.transition == 97 {
                    break;
                }
                sim::drive(&mut g.s, 0);
            }
        }
        19 => {
            g.s = game::Run::new(4, 2, 0, 43, false);
            for _ in 0..4500 {
                if g.s.phase == Phase::Down && g.s.transition == 69 {
                    break;
                }
                if g.s.recap_ready() {
                    g.s.confirm_clear()
                } else if g.s.phase == Phase::Market {
                    g.s.next()
                } else if g.s.phase == Phase::Level {
                    g.s.choose(0)
                } else {
                    g.s.tick(Input {
                        aim: Some(g.s.p - Vec2::X),
                        ..Default::default()
                    })
                }
            }
        }
        i if (20..20 + data::WEAPON_COUNT).contains(&i) => g.s = sim::showcase(i - 20),
        i if i >= 20 + data::WEAPON_COUNT => {
            g.s = sim::threat_showcase(i - data::WEAPON_COUNT + 14)
        }
        10 => g.screen = Screen::Stats,
        11 => {
            for _ in 0..8000 {
                sim::drive(&mut g.s, 0)
            }
            g.screen = Screen::End
        }
        _ => {}
    }
}
#[derive(Default)]
struct FpsCounter {
    elapsed: f32,
    frames: u32,
    value: u32,
}
impl FpsCounter {
    // Count rendered frames independently of the fixed simulation and its time cap.
    fn sample(&mut self, seconds: f32) {
        if seconds <= 0. {
            return;
        }
        self.elapsed += seconds;
        self.frames += 1;
        if self.elapsed >= 0.25 || self.value == 0 {
            self.value = (self.frames as f32 / self.elapsed).round() as u32;
            self.frames = 0;
            self.elapsed = 0.;
        }
    }
    fn draw(&self, a: &art::Art) {
        art::fill(581., 5., 55., 15., data::INK, 0.94);
        art::rect(581., 5., 1.5, 15., data::CY);
        a.text(587., 9., 1., data::CY, "FPS");
        a.right(632., 9., 1., data::ICE, &self.value.to_string());
    }
}
#[test]
fn fps_counts_real_frame_time() {
    let mut meter = FpsCounter::default();
    for _ in 0..31 {
        meter.sample(1. / 120.)
    }
    assert_eq!(meter.value, 120);
    meter.sample(0.25);
    assert_eq!(meter.value, 4);
}
#[macroquad::main(config)]
async fn main() {
    let tour = std::env::args().any(|s| s == "--tour");
    let review = tour && std::env::args().any(|s| s == "--attacks");
    let demo = std::env::args().any(|s| s == "--playtest") || tour;
    let mut g = App::new(demo);
    let a = art::Art::load();
    let mut audio = audio::Audio::new().await;
    if demo {
        audio.set_output_gain(0.);
    }
    let mut fps = FpsCounter::default();
    let mut frame = 0;
    let mut fade_in: f32 = 0.;
    let mut pending = false;
    let mut bloom = false;
    let mut accumulator = 0.;
    let mut tick = 0.;
    loop {
        if review {
            g.screen = Screen::Run;
            if !sim::review_frame(&mut g.s, frame) {
                break;
            }
        } else if tour {
            if frame == 20 + data::WEAPON_COUNT + 14 {
                break;
            }
            tour_state(&mut g, frame)
        }
        let frame_time = get_frame_time();
        fps.sample(frame_time);
        let dt = if review {
            1. / 30.
        } else {
            frame_time.min(MAX_FRAME_TIME)
        };
        tick += dt;
        let size = vec2(screen_width(), screen_height()).max(Vec2::ONE);
        let scale = (size.x / 640.).min(size.y / 360.);
        let border = (size - vec2(640., 360.) * scale) * 0.5;
        let mouse = (Vec2::from(mouse_position()) - border) / scale;
        ui::poll_keys();
        g.input(mouse, tick);
        if key(KeyCode::F11) {
            ui::toggle_full()
        }
        let before = g.s.phase;
        if !tour
            && g.simulation_active()
            && !key(KeyCode::Escape)
            && !key(KeyCode::Tab)
            && focused()
        {
            let axis = |a, b, c, d| {
                (is_key_down(a) || is_key_down(b)) as i32 as f32
                    - (is_key_down(c) || is_key_down(d)) as i32 as f32
            };
            let mut walk = vec2(
                axis(KeyCode::D, KeyCode::Right, KeyCode::A, KeyCode::Left),
                axis(KeyCode::S, KeyCode::Down, KeyCode::W, KeyCode::Up),
            );
            if is_mouse_button_down(MouseButton::Middle) && mouse.distance(g.s.p) > 3. {
                walk = mouse - g.s.p
            }
            accumulator += dt;
            pending |= key(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Right);
            bloom |= key(KeyCode::E)
                || (mouse.y >= 330.
                    && mouse.x > 180.
                    && mouse.x < 360.
                    && is_mouse_button_pressed(MouseButton::Left));
            if g.recap_pressed() {
                g.s.confirm_clear();
                pending = false;
                bloom = false;
            }
            while accumulator >= STEP && g.s.phase.running() {
                g.s.tick(Input {
                    walk,
                    dash: pending,
                    bloom,
                    aim: (mouse.y < 330. && is_mouse_button_down(MouseButton::Left))
                        .then_some(mouse),
                });
                pending = false;
                bloom = false;
                accumulator -= STEP;
            }
            if !g.s.phase.running() {
                if matches!(before, Phase::Clear | Phase::Down) {
                    fade_in = 0.22;
                }
                g.cursor = 0;
                accumulator = 0.;
                if matches!(g.s.phase, Phase::Won | Phase::Lost) {
                    g.finish()
                }
            }
        }
        let playing = g.screen == Screen::Run && g.s.phase == Phase::Fight;
        let shake = if playing && !g.save.quiet {
            vec2((tick * 183.).sin(), (tick * 135.).cos()) * g.s.shake
        } else {
            Vec2::ZERO
        };
        clear_background(BLACK);
        let mut camera = Camera2D::from_display_rect(Rect::new(
            -border.x / scale + shake.x,
            -border.y / scale + shake.y,
            size.x / scale,
            size.y / scale,
        ));
        camera.zoom.y = camera.zoom.y.abs();
        set_camera(&camera);
        let live_input =
            !tour && g.screen == Screen::Run && matches!(g.s.phase, Phase::Ready | Phase::Fight);
        // Keep the last combat input from also buying a card or restarting the run.
        if fade_in < 0.22 {
            g.draw(&a);
        }
        if fade_in > 0. {
            art::fill(0., 0., 640., 360., data::INK, fade_in / 0.22);
            fade_in = (fade_in - dt).max(0.);
        }
        if live_input {
            if key(KeyCode::Escape)
                || !focused()
                || mouse.x > 565. && mouse.y > 330. && is_mouse_button_pressed(MouseButton::Left)
            {
                g.go(Screen::Pause)
            } else if key(KeyCode::Tab) {
                g.stats()
            }
        }
        if g.save.show_fps {
            // Keep the readout anchored to the viewport during combat shake.
            if shake != Vec2::ZERO {
                camera.target -= shake;
                set_camera(&camera);
            }
            fps.draw(&a);
        }
        set_default_camera();
        if border.x > 0.5 {
            draw_rectangle(0., 0., border.x, size.y, BLACK);
            draw_rectangle(size.x - border.x, 0., border.x, size.y, BLACK)
        }
        if border.y > 0.5 {
            draw_rectangle(0., 0., size.x, border.y, BLACK);
            draw_rectangle(0., size.y - border.y, size.x, border.y, BLACK)
        }
        audio.update(
            &g.save,
            std::mem::take(&mut g.s.sfx),
            tick,
            playing,
            g.s.live_boss(),
            dt,
        );

        if tour {
            let folder = if review {
                "captures/attacks"
            } else {
                "captures"
            };
            let _ = std::fs::create_dir_all(folder);
            get_screen_data().export_png(&format!("{folder}/{frame:02}.png"))
        }
        if g.quit || demo && key(KeyCode::F10) {
            break;
        }
        frame += 1;
        next_frame().await;
    }
}
