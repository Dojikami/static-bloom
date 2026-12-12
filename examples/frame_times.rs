// cargo run --release --locked --example frame_times -- --sound --uncapped
// See PERFORMANCE.md for workloads. Uses an in-memory player profile.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use macroquad::prelude::*;
use static_bloom::data::SPAWN_LIMIT;
use static_bloom::game::{dir, Input, Phase, Run, MAX_FRAME_TIME, MID, READY_FRAMES, STEP};
use static_bloom::{art, audio, sim, ui};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    time::Instant,
};
use ui::{App, Screen};

static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

#[cfg(windows)]
fn thread_cycles() -> u64 {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
    }
    let mut n = 0;
    // SAFETY: the pseudo-handle is used on the calling thread and n is writable.
    unsafe { assert_ne!(QueryThreadCycleTime(GetCurrentThread(), &mut n), 0) }
    n
}

#[cfg(not(windows))]
fn thread_cycles() -> u64 {
    0
}

fn option(name: &str) -> bool {
    std::env::args().any(|s| s == name)
}
fn config() -> macroquad::conf::Conf {
    START.get_or_init(Instant::now);
    let mut cfg = Conf {
        window_title: "Static Bloom | Frame time test".into(),
        window_width: 1920,
        window_height: 1080,
        high_dpi: true,
        fullscreen: option("--fullscreen"),
        ..Default::default()
    };
    if option("--uncapped") {
        cfg.platform.swap_interval = Some(0);
    }
    art::config(cfg)
}

fn scene(target: usize) -> Run {
    if target == 0 {
        // Continue an actual seed with its earned gear, levels and normal spawns.
        let mut s = Run::new(0, 0, 0, 42, false);
        for _ in 0..50000 {
            if s.wave == 11 && s.phase == Phase::Fight && s.timer >= 34. {
                return s;
            }
            sim::drive(&mut s, 0);
        }
        panic!("seed did not reach wave 11");
    }
    let mut s = Run::new(2, 2, 0, 42, false);
    s.wave = 11;
    s.next();
    for _ in 0..READY_FRAMES {
        s.tick(Input::default())
    }
    s.timer = 12.;
    s.spawn = 60.;
    s.inv = 60.;
    s.rigs.clear();
    use static_bloom::data::arm_id;
    for k in [
        arm_id::LIVE_WIRE,
        arm_id::FIREWORK,
        arm_id::MOON_EDGE,
        arm_id::RIPTIDE,
    ] {
        for _ in 0..4 {
            s.equip(k);
        }
    }
    s.rate = 2.7;
    s.range = 1.45;
    s.crit = 0.45;
    use static_bloom::data::{Cyber, CYBER_START};
    s.equip(CYBER_START + Cyber::ForkBomb as usize);
    s.equip(CYBER_START + Cyber::Aftershock as usize);
    // Keep the Regent firing throughout the stress window.
    s.enemies[0].hp = 1e7;
    s.enemies[0].max = 3e7;
    s.enemies[0].age = 1.;
    s
}
fn step(s: &mut Run, target: usize, seq: &mut usize) {
    if target == 0 {
        sim::drive(s, 0);
    } else {
        // Replace casualties immediately with fully active enemies. Use normal
        // AI, projectiles, collisions, damage, drops and VFX, not static sprites.
        while s.enemies.len() < target {
            let j = *seq;
            *seq += 1;
            let p = vec2(45. + (j * 227 % 550) as f32, 55. + (j * 97 % 250) as f32);
            let k = [6, 7, 8, 9, 11, 9, 7, 10, 9, 12][j % 10];
            s.spawn_enemy(k, p, j.is_multiple_of(4));
            let e = s.enemies.last_mut().unwrap();
            e.age = 0.1 + (j % 41) as f32 * 0.03;
            e.cd = 0.15 + (j % 67) as f32 * 0.03;
        }
        let t = s.timer;
        let dest = MID + dir(t * 0.79) * vec2(156., 93.);
        s.tick(Input {
            walk: (dest - s.p).normalize_or_zero(),
            ..Default::default()
        })
    }
    if s.phase == Phase::Level {
        sim::drive(s, 0);
    }
    assert_eq!(s.phase, Phase::Fight);
}
#[derive(Default)]
struct Sample {
    ms: f64,
    step: f64,
    draw: f64,
    audio: f64,
    present: f64,
    ticks: usize,
    active: usize,
    shots: usize,
    fx: usize,
    drops: usize,
    hazards: usize,
    plays: u64,
}

#[cfg(windows)]
fn memory() -> (usize, usize, u32) {
    // PROCESS_MEMORY_COUNTERS_EX, including PrivateUsage at the end.
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        faults: u32,
        peak_ws: usize,
        ws: usize,
        pools: [usize; 4],
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, out: *mut Counters, size: u32) -> i32;
        fn GetProcessHandleCount(process: isize, count: *mut u32) -> i32;
    }
    let mut c = Counters::default();
    let mut handles = 0;
    let size = std::mem::size_of::<Counters>() as u32;
    // SAFETY: the current process pseudo-handle needs no close. Both buffers
    // are writable and sized to the Windows ABI for the entire call.
    unsafe {
        let process = GetCurrentProcess();
        assert_ne!(K32GetProcessMemoryInfo(process, &mut c, size), 0);
        assert_ne!(GetProcessHandleCount(process, &mut handles), 0);
    }
    (c.private, c.ws, handles)
}
#[cfg(not(windows))]
fn memory() -> (usize, usize, u32) {
    (0, 0, 0)
}

fn record(
    folder: &str,
    name: &str,
    rows: &[Sample],
    soak: bool,
    summary: &mut File,
    temps: &mut Vec<f64>,
) {
    if !soak {
        let mut w = BufWriter::new(File::create(format!("{folder}/{name}.csv")).unwrap());
        writeln!(w,"frame_ms,simulation_ms,draw_submit_ms,audio_ms,next_frame_ms,ticks,active_enemies,shots,effects,drops,hazards,plays").unwrap();
        for r in rows {
            writeln!(
                w,
                "{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{},{},{},{},{}",
                r.ms,
                r.step,
                r.draw,
                r.audio,
                r.present,
                r.ticks,
                r.active,
                r.shots,
                r.fx,
                r.drops,
                r.hazards,
                r.plays
            )
            .unwrap()
        }
        w.flush().unwrap()
    }
    let n = rows.len();
    let seconds = rows.iter().map(|r| r.ms).sum::<f64>() / 1000.;
    let mut stats = |f: fn(&Sample) -> f64| {
        temps.clear();
        temps.extend(rows.iter().map(f));
        temps.sort_unstable_by(f64::total_cmp);
        let q = |p: usize| temps[(n * p).div_ceil(100) - 1];
        format!("{:.4},{:.4},{:.4},{:.4}", q(50), q(95), q(99), q(100))
    };
    let slow = |budget: f64| rows.iter().filter(|r| r.ms > budget).count();
    let peak = |f: fn(&Sample) -> usize| rows.iter().map(f).max().unwrap();
    let plays: u64 = rows.iter().map(|r| r.plays).sum();
    let (private, ws, handles) = memory();
    writeln!(summary,"{name},{seconds:.3},{n},{:.2},{},{},{},{},{},{},{},{},{},{},{},{},{},{plays},{private},{ws},{handles}",
        n as f64/seconds, stats(|r|r.ms), stats(|r|r.step), stats(|r|r.draw), stats(|r|r.audio), stats(|r|r.present),
        slow(1000./60.),slow(1000./30.),slow(50.),peak(|r|r.active),peak(|r|r.shots),peak(|r|r.fx),peak(|r|r.drops),peak(|r|r.hazards)).unwrap();
}

#[macroquad::main(config)]
async fn main() {
    let full = option("--fullscreen");
    let uncapped = option("--uncapped");
    let soak = option("--soak");
    let rotate = option("--rotate") && !soak;
    let sound = option("--sound") || soak;
    let folder = format!(
        "captures/timing/after/{}-{}-{}",
        if rotate && full {
            "full-rotated"
        } else if rotate {
            "window-rotated"
        } else if full {
            "full"
        } else {
            "window"
        },
        if uncapped { "uncapped" } else { "default" },
        if soak {
            "soak"
        } else if sound {
            "mixed"
        } else {
            "muted"
        }
    );
    fs::create_dir_all(&folder).unwrap();
    let err_path = format!("{folder}/panic.txt");
    // A cancelled rerun must not inherit a success marker or error from last time.
    for path in [format!("{folder}/done.txt"), err_path.clone()] {
        if let Err(err) = fs::remove_file(path) {
            assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
        }
    }
    std::panic::set_hook(Box::new(move |info| {
        let _ = fs::write(&err_path, info.to_string());
    }));
    let mut app = App::new(true);
    app.screen = Screen::Run;
    let art = art::Art::load();
    let mut audio = audio::Audio::new().await;
    if sound {
        app.save.music = 3;
        app.save.sound = 4;
        // Keep every source active in WASAPI, with near-silent output for unattended runs.
        audio.set_output_gain(0.00001);
    }
    let mut report = File::create(format!("{folder}/summary.csv")).unwrap();
    write!(report, "scene,seconds,frames,fps").unwrap();
    for field in ["frame", "sim", "draw", "audio", "next"] {
        for p in ["p50", "p95", "p99", "max"] {
            write!(report, ",{field}_{p}").unwrap()
        }
    }
    writeln!(report,",over16,over33,over50,peak_enemies,peak_shots,peak_effects,peak_drops,peak_hazards,plays,private_bytes,working_set,handles").unwrap();
    let mut trace = File::create(format!("{folder}/slow.csv")).unwrap();
    let mut waits = rotate.then(|| {
        let mut file = File::create(format!("{folder}/handoff.csv")).unwrap();
        writeln!(
            file,
            "scene,frame,since_config_s,frame_ms,next_frame_ms,main_thread_cycles_in_handoff"
        )
        .unwrap();
        file
    });
    writeln!(trace,"scene,frame,frame_ms,simulation_ms,draw_ms,audio_ms,next_frame_ms,ticks,enemies,shots,effects").unwrap();
    let mut clock = 0.;
    let mut rows = Vec::with_capacity(if uncapped { 120000 } else { 10000 });
    let mut temps = Vec::with_capacity(rows.capacity());
    let mut accumulator = 0.;
    let mut last = Instant::now();
    let mut dt = STEP;
    for index in 0..if soak { 30 } else { 3 } {
        let (name, target) = if soak {
            (
                format!("block{:02}", index + 1),
                [SPAWN_LIMIT, SPAWN_LIMIT * 2][index % 2],
            )
        } else {
            let order = if rotate { (index + 1) % 3 } else { index };
            let (label, count) = [
                ("wave11", 0),
                ("crowd", SPAWN_LIMIT),
                ("overload", SPAWN_LIMIT * 2),
            ][order];
            (label.to_owned(), count)
        };
        app.s = scene(target);
        let mut seq = 0;
        rows.clear();
        let mut measured = 0.;
        let mut warmup = if soak && index > 0 { 2. } else { 0. };
        if !soak || index == 0 {
            last = Instant::now();
            accumulator = 0.;
            dt = STEP;
        }
        loop {
            if is_key_pressed(KeyCode::Escape) {
                return;
            }
            let size = vec2(screen_width(), screen_height());
            let scale = (size.x / 640.).min(size.y / 360.);
            let border = (size - vec2(640., 360.) * scale) * 0.5;
            clock += dt;
            ui::poll_keys();
            app.input(Vec2::ZERO, clock);
            let start = Instant::now();
            accumulator += dt;
            let mut steps = 0;
            while accumulator >= STEP {
                step(&mut app.s, target, &mut seq);
                accumulator -= STEP;
                steps += 1;
            }
            let draw = Instant::now();
            let shake = vec2((clock * 183.).sin(), (clock * 135.).cos()) * app.s.shake;
            clear_background(BLACK);
            let mut camera = Camera2D::from_display_rect(Rect::new(
                -border.x / scale + shake.x,
                -border.y / scale + shake.y,
                size.x / scale,
                size.y / scale,
            ));
            camera.zoom.y = camera.zoom.y.abs();
            set_camera(&camera);
            app.draw(&art);
            set_default_camera();
            if border.x > 0.5 {
                draw_rectangle(0., 0., border.x, size.y, BLACK);
                draw_rectangle(size.x - border.x, 0., border.x, size.y, BLACK);
            }
            if border.y > 0.5 {
                draw_rectangle(0., 0., size.x, border.y, BLACK);
                draw_rectangle(0., size.y - border.y, size.x, border.y, BLACK);
            }
            let mix = Instant::now();
            let plays = audio.triggers;
            audio.update(
                &app.save,
                std::mem::take(&mut app.s.sfx),
                clock,
                true,
                app.s.live_boss(),
                dt,
            );

            let audio_ms = mix.elapsed().as_secs_f64() * 1000.;
            let s = &app.s;
            let mut row = Sample {
                ms: 0.,
                step: (draw - start).as_secs_f64() * 1000.,
                draw: (mix - draw).as_secs_f64() * 1000.,
                audio: audio_ms,
                present: 0.,
                ticks: steps,
                plays: audio.triggers - plays,
                active: s.enemies.iter().filter(|e| e.age >= 0.).count(),
                shots: s.shots.len(),
                fx: s.fx.len(),
                drops: s.drops.len(),
                hazards: s.zones.len(),
            };
            let cycles = if rotate { thread_cycles() } else { 0 };
            let swap = Instant::now();
            next_frame().await;
            let now = Instant::now();
            let interval = (now - last).as_secs_f64();
            last = now;
            dt = (interval as f32).min(MAX_FRAME_TIME);
            if warmup >= 2. {
                measured += interval;
                row.ms = interval * 1000.;
                row.present = (now - swap).as_secs_f64() * 1000.;
                if let Some(file) = waits.as_mut().filter(|_| row.ms > 1000. / 60.) {
                    let used = thread_cycles().saturating_sub(cycles);
                    writeln!(
                        file,
                        "{name},{},{:.6},{:.4},{:.4},{used}",
                        rows.len(),
                        now.duration_since(*START.get().unwrap()).as_secs_f64(),
                        row.ms,
                        row.present
                    )
                    .unwrap();
                }
                rows.push(row);
                if measured >= if soak { 30. } else { 15. } {
                    break;
                }
            } else {
                warmup += interval;
            }
        }
        for (i, r) in rows.iter().enumerate().filter(|(_, r)| r.ms > 1000. / 60.) {
            writeln!(
                trace,
                "{name},{i},{:.4},{:.4},{:.4},{:.4},{:.4},{},{},{},{}",
                r.ms, r.step, r.draw, r.audio, r.present, r.ticks, r.active, r.shots, r.fx
            )
            .unwrap();
        }
        record(&folder, &name, &rows, soak, &mut report, &mut temps);
        let (w, h) = miniquad::window::screen_size();
        if index == 0 {
            fs::write(format!("{folder}/display.txt"), format!("{w} x {h}")).unwrap()
        }
    }
    fs::write(
        format!("{folder}/done.txt"),
        format!("{} sounds started including warmup", audio.triggers),
    )
    .unwrap();
}

// Repeatedly rebuild the world and settle rewards on one temporary profile.
// Hold seed, equipment and route constant so later timings are comparable.
#[test]
#[ignore = "extended campaign lifecycle test"]
fn campaign_soak() {
    fs::create_dir_all("captures/timing/after").unwrap();
    let mut report = File::create("captures/timing/after/campaigns.csv").unwrap();
    writeln!(
        report,
        "campaign,fight_ticks,score,elapsed_ms,private_bytes,working_set,handles"
    )
    .unwrap();
    let mut app = App::new(true);
    let mut expected = None;
    for n in 1..=120 {
        let start = Instant::now();
        app.screen = Screen::Run;
        app.s = Run::new(0, 0, 0, 42, false);
        let mut ticks = 0;
        for _ in 0..54000 {
            ticks += usize::from(app.s.phase == Phase::Fight);
            sim::drive(&mut app.s, 0);
            if matches!(app.s.phase, Phase::Won | Phase::Lost) {
                break;
            }
        }
        assert_eq!(app.s.phase, Phase::Won);
        app.finish();
        let elapsed = start.elapsed().as_secs_f64() * 1000.;
        let score = app.s.score();
        assert_eq!(*expected.get_or_insert((ticks, score)), (ticks, score));
        assert_eq!(app.save.wins, n);
        let (private, ws, handles) = memory();
        writeln!(
            report,
            "{n},{ticks},{score},{elapsed:.4},{private},{ws},{handles}"
        )
        .unwrap();
    }
}
