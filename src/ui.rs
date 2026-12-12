mod market;
use crate::{art::*, data::*, game::*, profile::Save};
use macroquad::prelude::{self as m, vec2, KeyCode as K, MouseButton as MB, Vec2};
// Some Windows accessibility keyboards send characters without hardware scan codes.
thread_local! {static TEXT_KEY:std::cell::Cell<Option<K>>=const{std::cell::Cell::new(None)};}
pub fn poll_keys() {
    let mut fallback = None;
    while let Some(c) = m::get_char_pressed() {
        if m::is_key_pressed(K::Unknown) {
            fallback = Some(match c.to_ascii_lowercase() {
                '\r' | '\n' => K::Enter,
                '\u{1b}' => K::Escape,
                '\t' => K::Tab,
                ' ' => K::Space,
                'a' => K::A,
                'd' => K::D,
                'w' => K::W,
                's' => K::S,
                'q' => K::Q,
                'e' => K::E,
                'r' => K::R,
                'f' => K::F,
                'p' => K::P,
                '1' => K::Key1,
                '2' => K::Key2,
                '3' => K::Key3,
                '4' => K::Key4,
                _ => continue,
            })
        }
    }
    TEXT_KEY.set(fallback);
}
pub fn key(k: K) -> bool {
    m::is_key_pressed(k)
        || TEXT_KEY.get() == Some(k)
        || (k == K::Enter && m::is_key_pressed(K::KpEnter))
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Home,
    Pick,
    Chips,
    Guide,
    Settings,
    Run,
    Pause,
    Stats,
    End,
}
use crate::game::Run as Game;
use Screen::*;
pub struct App {
    pub screen: Screen,
    pub s: Game,
    pub save: Save,
    pub hover: Vec2,
    pub cursor: usize,
    pub quit: bool,
    pub hero: usize,
    pub mode: usize,
    pub daily: bool,
    pub safe: bool,
    pub demo: bool,
    prev: Screen,
    return_to: Screen,
    moved: bool,
    ok: bool,
    msg: String,
    until: f32,
    clock: f32,
    sell: Option<usize>,
    day: i32,
}
pub fn day() -> i32 {
    (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400) as i32
}
impl App {
    pub fn new(demo: bool) -> Self {
        let day = day();
        let mut save = if demo {
            Save {
                music: 0,
                sound: 0,
                numbers: true,
                open: 4095,
                ..Default::default()
            }
        } else {
            Save::load()
        };
        if save.day != day {
            save.day = day;
            save.daily = 0
        }
        Self {
            screen: Home,
            s: Game::new(0, 0, 0, 42, false),
            safe: !save.read_only,
            save,
            hover: Vec2::ZERO,
            cursor: 0,
            quit: false,
            hero: 0,
            mode: 0,
            daily: false,
            demo,
            prev: Home,
            return_to: Home,
            moved: false,
            ok: false,
            msg: String::new(),
            until: 0.,
            clock: 0.,
            sell: None,
            day,
        }
    }
    pub fn simulation_active(&self) -> bool {
        self.screen == Screen::Run && self.s.phase.running()
    }
    pub fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.cursor = 0;
        self.sell = None;
        self.until = 0.;
        self.s.sfx.play(Cue::Menu);
        self.ok = false
    }
    pub fn store(&mut self) {
        if !self.demo {
            self.safe = self.save.write()
        }
    }
    fn say(&mut self, text: &str) {
        self.msg = text.into();
        self.until = self.clock + 1.7
    }
    pub fn start(&mut self) {
        let seed = if self.daily {
            self.day as u64 * 1187
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
                % 100000000
        };
        self.s = Game::new(
            self.hero,
            if self.daily { 1 } else { self.mode },
            if self.daily { 0 } else { self.save.chip },
            seed,
            self.daily,
        );
        self.go(Run)
    }
    pub fn finish(&mut self) {
        let won = self.s.phase == Phase::Won;
        let r = &mut self.save;
        r.bank += self.s.reward();
        r.kills += self.s.kills;
        r.runs += 1;
        r.wins += won as i32;
        r.best = r.best.max(self.s.score());
        r.record[self.hero] = r.record[self.hero].max(self.s.wave as i32 + won as i32);
        if self.s.daily {
            r.daily = r.daily.max(self.s.score())
        }
        self.store();
        self.go(End);
        self.s.sfx.play(if won { Cue::Reward } else { Cue::Hurt })
    }
    pub fn input(&mut self, mouse: Vec2, t: f32) {
        self.moved = mouse.distance(self.hover) > 0.2;
        self.hover = mouse;
        self.clock = t;
        self.ok = key(K::Enter);
        if key(K::P) {
            self.save.show_fps = !self.save.show_fps;
            self.store();
        }
    }
    fn nav(&mut self, n: usize, grid: usize) {
        let mut delta = (key(K::Down) || key(K::S)) as i32 - (key(K::Up) || key(K::W)) as i32;
        if grid > 0 {
            delta *= grid as i32;
            delta += (key(K::Right) || key(K::D)) as i32 - (key(K::Left) || key(K::A)) as i32
        }
        if delta != 0 {
            self.cursor = (self.cursor as i32 + delta).rem_euclid(n as i32) as usize;
            self.s.sfx.play(Cue::Menu)
        }
    }
    fn hit(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        m::Rect::new(x, y, w, h).contains(self.hover)
    }
    fn click(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.hit(x, y, w, h) && m::is_mouse_button_pressed(MB::Left)
    }
    #[allow(clippy::too_many_arguments)]
    fn btn(
        &mut self,
        a: &Art,
        i: usize,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        c: u32,
    ) -> bool {
        if self.moved && self.hit(x, y, w, h) {
            self.cursor = i
        }
        let sel = self.cursor == i;
        if sel {
            rect(x, y, w, h, c);
            line(vec2(x + 6., y + h - 5.), vec2(x + 10., y + 5.), 2., INK, 1.)
        } else {
            fill(x, y, w, h, 0x101a30, 0.95);
            rect(x, y, 2., h, c)
        }
        let scale = if label.len() as f32 * 9. + 21. > w || h < 20. {
            1.
        } else {
            1.5
        };
        a.center(
            x + w / 2.,
            y + (h - 7. * scale) * 0.5,
            scale,
            if sel { INK } else { ICE },
            label,
        );
        self.click(x, y, w, h) || sel && self.ok
    }
    fn header(&self, a: &Art, label: &str, sub: &str) {
        a.text(24., 19., 2.5, ICE, label);
        a.right(615., 24., 1.5, GOLD, sub);
        rect(24., 46., 592., 1., 0x364364)
    }
    pub fn stats(&mut self) {
        self.prev = self.screen;
        self.go(Stats)
    }
    const RECAP: m::Rect = m::Rect::new(209., 239., 222., 28.);
    pub fn recap_pressed(&self) -> bool {
        self.s.recap_ready()
            && (key(K::Enter)
                || Self::RECAP.contains(self.hover) && m::is_mouse_button_pressed(MB::Left))
    }
    fn recap_button(&self, a: &Art) {
        let b = Self::RECAP;
        let hover = b.contains(self.hover);
        let color = if hover { ICE } else { GOLD };
        let label = match self.s.after_wave() {
            AfterWave::Victory => "VIEW RESULTS",
            AfterWave::Upgrade => "PICK UPGRADE",
            AfterWave::Core => "CLAIM CORE",
            AfterWave::Market => "OPEN SHOP",
        };
        rect(b.x - 2., b.y - 2., b.w + 4., b.h + 6., INK);
        rect(b.x, b.y, b.w, b.h, color);
        rect(b.x + 5., b.y + 5., 44., 18., INK);
        a.center(b.x + 27., b.y + 10., 1., color, "ENTER");
        a.center(339., b.y + 9., 1.5, INK, label);
        for i in [0., 6.] {
            let tip = vec2(
                b.x + b.w - 17.
                    + i
                    + if hover {
                        3.
                    } else {
                        (self.clock * 5.).sin() * 1.5
                    },
                b.y + 14.,
            );
            for y in [-5., 5.] {
                line(tip - vec2(4., y), tip, 2., INK, 1.)
            }
        }
    }
    pub fn draw(&mut self, a: &Art) {
        let t = self.clock;
        if !matches!(self.screen, Run | Pause | End)
            || self.screen == Run && self.s.phase == Phase::Market
        {
            a.backdrop(
                &a.title,
                if self.screen == Home {
                    0xffffff
                } else {
                    0x393755
                },
            );
            a.rain(t, if self.screen == Home { 173 } else { 42 });
        } else {
            a.fight(&self.s, t, &self.save);
            if self.screen == Run && self.s.recap_ready() {
                self.recap_button(a)
            }
            if self.screen != Run || !self.s.phase.running() {
                fill(0., 0., 640., 360., INK, 0.78)
            }
        }
        match self.screen {
            Home => {
                a.logo(39., 45., t);
                a.text(
                    44.,
                    25.,
                    1.,
                    CY,
                    "N I N T H   WEAPON_COUNT A R D     //     2 1 8 6",
                );
                a.text(43., 170., 1., ICE, "THREE ROOFS. TWELVE WAVES. ONE SIGNAL.");
                self.nav(6, 0);
                for (i, s) in [
                    "START RUN",
                    "DAILY SIGNAL",
                    "CHIP LAB",
                    "FIELD GUIDE",
                    "SETTINGS",
                    "QUIT",
                ]
                .iter()
                .enumerate()
                {
                    if self.btn(
                        a,
                        i,
                        42.,
                        193. + i as f32 * 23.,
                        181.,
                        20.,
                        s,
                        if i == 1 { CY } else { GOLD },
                    ) {
                        match i {
                            0 | 1 => {
                                self.daily = i == 1;
                                if self.day != day() {
                                    self.day = day();
                                    self.save.day = self.day;
                                    self.save.daily = 0;
                                }
                                self.go(Pick);
                                self.cursor = self.hero
                            }
                            2 => self.go(Chips),
                            3 => self.go(Guide),
                            4 => {
                                self.return_to = Home;
                                self.go(Settings)
                            }
                            _ => self.quit = true,
                        }
                        break;
                    }
                }
                fill(0., 340., 640., 20., INK, 0.85);
                a.text(
                    15.,
                    347.,
                    1.,
                    DIM,
                    "ARROWS / ENTER     MOUSE     P FPS     F11 FULLSCREEN",
                );
                a.right(
                    625.,
                    347.,
                    1.,
                    GOLD,
                    &format!("BEST {:06}     {} PETALS", self.save.best, self.save.bank),
                );
            }
            Pick => self.pick(a),
            Chips => self.lab(a),
            Guide => self.guide(a),
            Settings => self.settings(a),
            Pause => self.pause(a),
            Stats => self.details(a),
            Run => match self.s.phase {
                Phase::Core => self.core(a),
                Phase::Level => self.level(a),
                Phase::Market => self.market(a),
                _ => {}
            },
            End => self.end(a),
        }
        if self.until > t || !self.safe {
            let txt = if self.safe {
                self.msg.as_str()
            } else if self.save.read_only {
                "PROFILE UNREADABLE / SAVING DISABLED"
            } else {
                "PROFILE SAVE FAILED"
            };
            let w = txt.len() as f32 * 6. + 18.;
            fill(320. - w * 0.5, 3., w, 15., INK, 1.);
            a.center(320., 7., 1., GOLD, txt)
        }
    }
    fn pick(&mut self, a: &Art) {
        self.header(
            a,
            if self.daily {
                "DAILY SIGNAL"
            } else {
                "CHOOSE A RUNNER"
            },
            &format!("{} PETALS", self.save.bank),
        );
        self.nav(6, 3);
        for i in 0..6 {
            let x = 24. + (i % 3) as f32 * 98.;
            let y = 61. + (i / 3) as f32 * 112.;
            if self.click(x, y, 91., 104.) {
                self.cursor = i
            }
            let c = COLORS[i];
            let sel = i == self.cursor;
            panel(x, y, 91., 104., if sel { c } else { 0x465575 });
            if sel {
                fill(x, y, 91., 104., c, 0.12);
                rect(x, y + 102., 91., 2., c)
            }
            let open = self.save.has(i) || self.daily;
            let p = vec2(x + 45., y + 43.);
            a.glow(p, 57., c, 0.32);
            a.actor(
                i,
                p,
                66.,
                false,
                if sel { (self.clock * 6.).sin() } else { 0. },
                false,
                if open { 1. } else { 0.42 },
            );
            a.center(p.x, y + 79., 1.5, if open { ICE } else { GOLD }, NAMES[i]);
            a.center(
                p.x,
                y + 92.,
                1.,
                if sel { c } else { DIM },
                if !open {
                    "LOCKED"
                } else if self.save.record[i] > FINAL_WAVE as i32 {
                    "CLEARED"
                } else {
                    ROLES[i].0
                },
            )
        }
        let h = self.cursor.min(5);
        self.hero = h;
        let c = COLORS[h];
        panel(327., 61., 289., 216., c);
        a.text(344., 78., 2.5, c, NAMES[h]);
        a.right(600., 84., 1., DIM, ROLES[h].0);
        let (_, d, e) = ROLES[h];
        a.text(344., 111., 1., ICE, d);
        a.text(344., 125., 1., ICE, e);
        a.text(344., 153., 1., DIM, "STARTING RIG");
        for (i, k) in [START[h], 6]
            .into_iter()
            .take(if h == 0 { 2 } else { 1 })
            .enumerate()
        {
            let x = 344. + i as f32 * 125.;
            weapon(k, vec2(x + 14., 178.), -0.55, 1.3);
            a.text(x + 32., 175., 1., ARMS[k].c, ARMS[k].name)
        }
        a.text(
            344.,
            205.,
            1.,
            DIM,
            if self.daily {
                "FIXED CHIP / ALL RUNNERS OPEN"
            } else {
                "BOOT CHIP / CHANGE IN LAB"
            },
        );
        let chip = if self.daily { 0 } else { self.save.chip };
        a.text(
            344.,
            219.,
            1.,
            CY,
            &format!("{}   {}", CHIPS[chip].0, CHIPS[chip].1),
        );
        a.text(
            344.,
            250.,
            1.,
            GOLD,
            &if self.daily {
                format!("UTC DAY {}  /  BEST {}", self.day, self.save.daily)
            } else {
                format!(
                    "RECORD   /   WAVE {:02}",
                    self.save.record[h].min(FINAL_WAVE as i32)
                )
            },
        );
        let open = self.save.has(h) || self.daily;

        let d = (key(K::E) || self.click(191., 293., 111., 30.)) as i32
            - (key(K::Q) || self.click(24., 293., 111., 30.)) as i32;
        if !self.daily && d != 0 {
            self.mode = (self.mode as i32 + d).rem_euclid(3) as usize;
            self.s.sfx.play(Cue::Menu)
        }
        panel(24., 293., 287., 30., DIM);
        a.center(
            167.,
            303.,
            1.5,
            ICE,
            &if self.daily {
                "OVERCLOCK".into()
            } else {
                format!("Q <   {}   > E", MODES[self.mode])
            },
        );
        a.text(
            24.,
            334.,
            1.,
            DIM,
            [
                "STANDARD THREAT / 1X PETALS",
                "HARDER WAVES / 2X PETALS",
                "LETHAL WAVES / 3X PETALS",
            ][if self.daily { 1 } else { self.mode }],
        );
        rect(327., 293., 289., 30., if open { GOLD } else { CY });
        a.center(
            471.,
            303.,
            1.5,
            INK,
            &if open {
                "ENTER   /   DROP IN".to_string()
            } else {
                format!("UNLOCK FOR {} PETALS", COST[h])
            },
        );
        a.right(615., 334., 1., DIM, "ESC   /   BACK");
        if self.ok || self.click(327., 293., 289., 30.) {
            if open {
                self.start()
            } else if self.save.bank >= COST[h] {
                self.save.open |= 1 << h;
                self.save.bank -= COST[h];
                self.store();
                self.s.sfx.play(Cue::Reward)
            } else {
                self.say("EARN PETALS BY CLEARING WAVES")
            }
        }
        if key(K::Escape) || self.click(498., 329., 119., 22.) {
            self.go(Home)
        }
    }
    fn lab(&mut self, a: &Art) {
        self.header(a, "CHIP LAB", &format!("{} PETALS", self.save.bank));
        self.nav(6, 3);
        a.text(
            24.,
            60.,
            1.,
            DIM,
            "BUY PERMANENT CHIPS WITH PETALS. EQUIP ONE FOR YOUR NEXT RUN.",
        );
        for (i, (name, desc, cost)) in CHIPS.iter().enumerate() {
            let x = 24. + (i % 3) as f32 * 200.;
            let y = 80. + (i / 3) as f32 * 101.;
            if self.moved && self.hit(x, y, 192., 93.) {
                self.cursor = i
            }
            let sel = self.cursor == i;
            let c = if sel { GOLD } else { CY };
            panel(x, y, 192., 93., if sel { GOLD } else { 0x517799 });
            icon(vec2(x + 29., y + 28.), i, c);
            a.text(x + 56., y + 22., 2., ICE, name);
            a.text(x + 14., y + 52., 1., DIM, desc);
            let owned = self.save.has(i + 6);
            a.text(
                x + 14.,
                y + 71.,
                1.,
                c,
                &if i == self.save.chip {
                    "[ EQUIPPED ]".to_string()
                } else if owned {
                    "EQUIP".into()
                } else {
                    format!("BUY / {} PETALS", cost)
                },
            );
            if sel && self.ok || self.click(x, y, 192., 93.) {
                if owned || self.save.bank >= *cost {
                    if !owned {
                        self.save.bank -= cost;
                        self.save.open |= 1 << (i + 6)
                    }
                    self.save.chip = i;
                    self.store();
                    self.s.sfx.play(Cue::Reward)
                } else {
                    self.say("INSUFFICIENT PETALS")
                }
            }
        }
        a.text(
            24.,
            296.,
            1.,
            ICE,
            &format!(
                "RUNS {}    CLEARS {}    KILLS {}    BEST {}",
                self.save.runs, self.save.wins, self.save.kills, self.save.best
            ),
        );
        a.text(24., 329., 1., CY, "ENTER EQUIP / BUY");
        a.right(616., 329., 1., DIM, "ESC BACK");
        if key(K::Escape) || self.click(536., 312., 80., 40.) {
            self.go(Home)
        }
    }
    fn guide(&mut self, a: &Art) {
        self.header(a, "FIELD GUIDE", "ESC / BACK");
        panel(24., 59., 592., 266., CY);
        for (i, (k, v)) in [
            (
                "OBJECTIVE",
                format!("SURVIVE {FINAL_WAVE} WAVES. KILL EACH BOSS TO EXIT ITS WAVE.").as_str(),
            ),
            (
                "WASD / ARROWS",
                "MOVE. YOUR RIG ATTACKS THE NEAREST THREAT AUTOMATICALLY.",
            ),
            (
                "MOUSE",
                "HOLD LEFT TO AIM OR MIDDLE TO MOVE. WIRE AUTO-TARGETS.",
            ),
            (
                "SPACE / RMB",
                "DASH THROUGH ATTACKS. USE A DIRECTION TO STEER.",
            ),
            (
                "E / BLOOM",
                "AT 100%, CLEAR BULLETS, SLOW FOES AND BOOST YOUR RATE.",
            ),
            (
                "GOLD TAP",
                "STAND INSIDE FOR CASH, HEALTH AND BLOOM. PROGRESS HOLDS.",
            ),
            (
                "CYAN SHARDS",
                "COLLECT FOR XP AND CASH. GREEN CROSSES RESTORE HEALTH.",
            ),
            (
                "AFTER WAVES",
                &format!(
                    "HEAL {:.0}%. BUY {RIG_SLOTS} DIFFERENT ARMS. DUPLICATES FUSE.",
                    WAVE_HEAL * 100.
                ),
            ),
            (
                "MARKET",
                &format!("RIGHT CLICK TO PIN AN OFFER. SELL ARMS FOR ${SELL_PER_TIER} PER TIER."),
            ),
            (
                "PETALS",
                "CLEAR WAVES AND SCORE KILLS TO UNLOCK RUNNERS AND CHIPS.",
            ),
            (
                "BOUNTY / B",
                "TAKE AN OPTIONAL HANDICAP. CLEAR THE NEXT WAVE FOR PAY.",
            ),
            (
                "DAILY SIGNAL",
                "SAME START SEED EACH UTC DAY. ALL RUNNERS AVAILABLE.",
            ),
            (
                "TAB / ESC",
                "INSPECT YOUR BUILD / PAUSE. F11 SWITCHES FULLSCREEN.",
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = 72. + i as f32 * 19.5;
            a.text(41., y, 1., if i == 5 { GOLD } else { CY }, k);
            a.text(154., y, 1., ICE, v)
        }
        if key(K::Escape) || self.ok || self.click(460., 10., 161., 38.) {
            self.go(Home)
        }
    }
    fn settings(&mut self, a: &Art) {
        self.header(a, "SETTINGS", "ESC / BACK");
        self.nav(7, 0);
        for (i, label) in [
            format!("MUSIC       {} / 5", self.save.music),
            format!("EFFECTS     {} / 5", self.save.sound),
            format!(
                "CAMERA SHAKE   {}",
                if self.save.quiet { "OFF" } else { "ON" }
            ),
            format!(
                "HIT NUMBERS    {}",
                if self.save.numbers { "ON" } else { "OFF" }
            ),
            format!(
                "FPS COUNTER / P   {}",
                if self.save.show_fps { "ON" } else { "OFF" }
            ),
            "FULLSCREEN / F11".into(),
            "BACK".into(),
        ]
        .iter()
        .enumerate()
        {
            if self.btn(a, i, 183., 64. + i as f32 * 37., 274., 29., label, CY)
                || self.cursor == i && (key(K::Left) || key(K::Right))
            {
                let d = if key(K::Left) { 5 } else { 1 };
                match i {
                    0 => self.save.music = (self.save.music + d) % 6,
                    1 => self.save.sound = (self.save.sound + d) % 6,
                    2 => self.save.quiet = !self.save.quiet,
                    3 => self.save.numbers = !self.save.numbers,
                    4 => self.save.show_fps = !self.save.show_fps,
                    5 => toggle_full(),
                    _ => self.go(self.return_to),
                }
                self.store();
                self.s.sfx.play(Cue::Menu);
                break;
            }
        }
        if key(K::Escape) {
            self.go(self.return_to)
        }
    }
    fn pause(&mut self, a: &Art) {
        self.nav(4, 0);
        a.center(320., 58., 3., GOLD, "PAUSED");
        for (i, s) in ["RESUME", "RIG DETAILS", "SETTINGS", "END RUN"]
            .iter()
            .enumerate()
        {
            if self.btn(
                a,
                i,
                211.,
                106. + i as f32 * 37.,
                218.,
                28.,
                s,
                if i == 3 { RED } else { GOLD },
            ) {
                match i {
                    0 => self.go(Run),
                    1 => self.stats(),
                    2 => {
                        self.return_to = Pause;
                        self.go(Settings)
                    }
                    _ => {
                        if matches!(self.s.phase, Phase::Market | Phase::Core) {
                            self.s.wave += 1
                        }
                        self.s.phase = Phase::Lost;
                        self.finish()
                    }
                }
                break;
            }
        }
        a.center(320., 274., 1., DIM, "END RUN BANKS EARNED PETALS");
        if key(K::Escape) {
            self.go(Run)
        }
    }

    fn details(&mut self, a: &Art) {
        let s = &self.s;
        self.header(
            a,
            "RIG DETAILS",
            &format!("{}   /   LV {}", NAMES[s.hero], s.level),
        );
        panel(24., 59., 278., 243., CY);
        panel(313., 59., 303., 243., PINK);
        for (i, (name, v)) in [
            ("HEALTH", format!("{:.0} / {}", s.hp, s.max)),
            (
                "ARMOR",
                format!("{:.0}% REDUCTION", 100. * s.armor / (20. + s.armor)),
            ),
            ("REGEN", format!("{:.1} HP/S", s.regen)),
            ("POWER", format!("{:.0}%", s.power * 100.)),
            (
                "MELEE / RANGED",
                format!("{:.0}% / {:.0}%", s.blade * 100., s.gun * 100.),
            ),
            ("RATE", format!("{:.0}%", s.rate_factor() * 100.)),
            (
                "CRIT / MULT",
                format!("{:.0}% / {:.2}X", s.crit.min(1.) * 100., s.multi),
            ),
            (
                "MOVE / DASH",
                format!("{:.0} / {:.2}S", s.speed, s.dash_time),
            ),
            (
                "PICKUP / REACH",
                format!("{:.0} / {:.0}%", s.magnet, s.range * 100.),
            ),
            ("BLOOM GAIN", format!("{:.0}%", s.gain * 100.)),
        ]
        .iter()
        .enumerate()
        {
            a.text(37., 73. + i as f32 * 13., 1., DIM, name);
            a.right(288., 73. + i as f32 * 13., 1., ICE, v)
        }
        for (i, r) in s.rigs.iter().enumerate() {
            let y = 211. + i as f32 * 21.;
            weapon(r.k, vec2(48., y + 3.), -0.45, 1.);
            a.text(
                66.,
                y,
                1.,
                ARMS[r.k].c,
                &format!("{} T{}", ARMS[r.k].name, r.tier),
            );
            a.right(
                289.,
                y,
                1.,
                ICE,
                &format!(
                    "{:.0} DMG {:.2}S",
                    s.base(r.k, r.tier) * s.power,
                    ARMS[r.k].cd / s.rate_factor()
                ),
            )
        }
        a.text(328., 73., 1., PINK, "CYBERWARE / HOVER FOR DETAILS");
        a.center(
            320.,
            308.,
            1.,
            if s.focus() { GOLD } else { DIM },
            if s.focus() {
                "FOCUS ACTIVE   /   +20% VS BOSSES, ELITES OR DISTANCE 95+"
            } else {
                "EQUIP 3 OR MORE RANGED ARMS AND NO MELEE TO GAIN FOCUS"
            },
        );
        let mut j = 0;
        let mut desc = String::new();
        for (k, &active) in s.cyber.iter().enumerate() {
            if !active {
                continue;
            }
            let x = 328. + (j % 2) as f32 * 140.;
            let y = 95. + (j / 2) as f32 * 14.;
            j += 1;
            a.text(
                x,
                y,
                1.,
                if k == 15 && s.used { DIM } else { ICE },
                CYBER[k].0,
            );
            if self.hit(x, y - 2., 135., 15.) {
                desc = format!("{} {}", CYBER[k].1, CYBER[k].2)
            }
        }
        if j == 0 {
            a.text(328., 95., 1., DIM, "NO IMPLANTS")
        }
        for (i, active) in s.cores.iter().enumerate() {
            if *active {
                let x = 328. + (i / 3) as f32 * 140.;
                a.text(x, 245., 1., GOLD, CORES[i].0);
                if self.hit(x, 243., 132., 14.) {
                    desc = format!("{} {}", CORES[i].1, CORES[i].2)
                }
            }
        }
        a.text(328., 262., 1., CY, &desc);
        a.text(
            328.,
            281.,
            1.,
            GOLD,
            &format!("SEED {} / TAPS {} / JOBS {}", s.seed, s.taps, s.jobs),
        );
        a.center(320., 326., 1.5, ICE, "TAB / ESC   RETURN");
        if key(K::Escape) || key(K::Tab) || self.ok || self.click(155., 310., 330., 47.) {
            self.go(self.prev)
        }
    }
    fn end(&mut self, a: &Art) {
        let win = self.s.phase == Phase::Won;
        let c = if win { GOLD } else { RED };
        self.nav(3, 0);
        panel(106., 31., 428., 300., c);
        a.center(
            320.,
            52.,
            3.,
            c,
            if win {
                "SIGNAL LIBERATED"
            } else {
                "SIGNAL LOST"
            },
        );
        a.center(
            320.,
            88.,
            1.,
            ICE,
            if win {
                "THE WARD IS FREE. THE CITY HEARS YOU."
            } else {
                "YOUR MEMORY SURVIVES IN THE NETWORK."
            },
        );
        a.actor(
            self.hero,
            vec2(172., 155.),
            79.,
            false,
            (self.clock * 5.).sin(),
            false,
            1.,
        );
        for (i, (k, v)) in [
            ("WAVE", format!("{:02} / {FINAL_WAVE}", self.s.wave)),
            ("KILLS", self.s.kills.to_string()),
            ("DAMAGE", self.s.damage.to_string()),
            ("SCORE", self.s.score().to_string()),
            ("PETALS", format!("+{}", self.s.reward())),
        ]
        .iter()
        .enumerate()
        {
            a.text(244., 117. + i as f32 * 17., 1., DIM, k);
            a.right(
                483.,
                117. + i as f32 * 17.,
                1.,
                if i == 4 { GOLD } else { ICE },
                v,
            )
        }
        for (i, s) in ["RUN AGAIN", "RIG DETAILS", "TITLE"].iter().enumerate() {
            if self.btn(a, i, 190., 211. + i as f32 * 33., 260., 25., s, c) {
                match i {
                    0 => self.start(),
                    1 => self.stats(),
                    _ => self.go(Home),
                }
                break;
            }
        }
        if key(K::Escape) {
            self.go(Home)
        }
    }
}
fn icon(p: Vec2, k: usize, c: u32) {
    for i in 0..4 {
        let d = dir(i as f32 * 1.5707964);
        for j in -1..=1 {
            let q = p + d * 11. + d.perp() * j as f32 * 6.;
            line(q, q + d * 5., 2., c, 1.)
        }
    }
    rect(p.x - 12., p.y - 12., 24., 24., c);
    rect(p.x - 10., p.y - 10., 20., 20., INK);
    let mut rng = Rng(k as u64 * 201 + 96);
    for x in 0..3 {
        for y in -2..3 {
            if rng.roll(2) == 1 {
                for sign in [-1., 1.] {
                    rect(
                        p.x + sign * x as f32 * 3. - 1.,
                        p.y + y as f32 * 3. - 1.,
                        2.5,
                        2.5,
                        c,
                    )
                }
            }
        }
    }
}
thread_local! {
    static FULL: std::cell::Cell<bool> =
        std::cell::Cell::new(std::env::args_os().any(|s| s == "--fullscreen"));
}
pub fn fullscreen() -> bool {
    FULL.get()
}
pub fn toggle_full() {
    let full = !fullscreen();
    FULL.set(full);
    m::set_fullscreen(full)
}
