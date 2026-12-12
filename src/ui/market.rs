//! Purchase, reroll, sale and upgrade selection screens.
use super::*;
impl App {
    fn card(&self, a: &Art, i: usize, x: f32, y: f32, w: f32, shop: bool) {
        let k = if shop {
            self.s.cards[i].id
        } else {
            self.s.choices[i]
        };
        let o = self.s.cards[i];
        let sel = self.cursor == i;
        let mid = x + w / 2.;
        if k == EMPTY.id {
            panel(x, y, w, 147., 0x36405a);
            a.center(mid, y + 67., 1.5, DIM, "SOLD");
            return;
        }
        let (name, d, e, label, c) = if k < WEAPON_COUNT {
            let arm = &ARMS[k];
            (
                arm.name,
                arm.desc,
                "",
                if melee(k) { "MELEE" } else { "RANGED" },
                arm.c,
            )
        } else if k < CYBER_START {
            let (n, d) = MODS[k - WEAPON_COUNT];
            (n, d, "", "AUGMENT", CY)
        } else {
            let (n, d, e) = CYBER[k - CYBER_START];
            (n, d, e, "CYBERWARE", PINK)
        };
        panel(x, y, w, 147., if sel { GOLD } else { c });
        if sel {
            fill(x, y, w, 147., GOLD, 0.08);
            rect(x, y, w, 2., GOLD)
        }
        a.text(x + 9., y + 9., 1., c, &format!("0{} / {}", i + 1, label));
        if shop && o.lock {
            a.right(x + w - 9., y + 9., 1., GOLD, "PIN")
        }
        let p = vec2(mid, y + 42.);
        a.glow(p, 37., c, 0.24);
        if k < WEAPON_COUNT {
            weapon(k, p, -0.54, 2.)
        } else {
            icon(p, k, c)
        }
        a.center(mid, y + 69., 1.5, ICE, name);
        a.center(mid, y + 89., 1., DIM, d);
        if k < WEAPON_COUNT {
            let arm = &ARMS[k];
            let tier = self
                .s
                .rigs
                .iter()
                .find(|a| a.k == k)
                .map(|a| a.tier + 1)
                .unwrap_or(1);
            a.center(
                mid,
                y + 103.,
                1.,
                c,
                &format!(
                    "{:.0} DMG / {:.2}S",
                    self.s.base(k, tier) * self.s.power,
                    arm.cd / self.s.rate_factor()
                ),
            );
        } else {
            a.center(mid, y + 103., 1., DIM, e)
        }
        let label = if shop {
            format!(
                "{}  ${}",
                if self.s.rigs.iter().any(|a| a.k == k) {
                    "FUSE"
                } else {
                    "BUY"
                },
                o.cost
            )
        } else {
            "INSTALL".into()
        };
        let color = if shop && o.cost > self.s.money {
            RED
        } else if sel {
            GOLD
        } else {
            c
        };
        if sel {
            rect(x + 5., y + 121., w - 10., 21., color)
        }
        a.center(mid, y + 128., 1., if sel { INK } else { color }, &label)
    }
    pub(super) fn core(&mut self, a: &Art) {
        self.nav(3, 1);
        a.center(320., 36., 3., GOLD, "BOSS CORE");
        a.center(
            320.,
            73.,
            1.,
            ICE,
            "SALVAGE ONE PROTOCOL   /   PERMANENT FOR THIS RUN",
        );
        let base = self.s.encounter().core_start.expect("core selection wave");
        for i in 0..3 {
            let x = 37. + i as f32 * 192.;
            let mid = x + 91.;
            if self.moved && self.hit(x, 101., 182., 176.) {
                self.cursor = i
            }
            let sel = i == self.cursor;
            let (n, d, e, cost, c) = CORES[base + i];
            panel(x, 101., 182., 176., if sel { GOLD } else { c });
            let p = vec2(mid, 136.);
            a.glow(p, 44., c, 0.47);
            icon(p, 54 + base + i, c);
            a.center(mid, 165., 2., c, n);
            a.center(mid, 192., 1., ICE, d);
            a.center(mid, 205., 1., ICE, e);
            a.center(mid, 226., 1., RED, cost);
            if sel {
                rect(x + 6., 248., 170., 22., GOLD)
            }
            a.center(
                mid,
                255.,
                1.,
                if sel { INK } else { c },
                &format!("{} / EXTRACT", i + 1),
            );
            if self.ok && sel
                || self.click(x, 101., 182., 176.)
                || key([K::Key1, K::Key2, K::Key3][i])
            {
                self.s.core(i);
                self.cursor = 0;
                break;
            }
        }
        a.center(320., 304., 1., DIM, "1 - 3 SELECT     /     TAB INSPECT");
        if key(K::Tab) {
            self.stats()
        } else if key(K::Escape) {
            self.go(Pause)
        }
    }
    pub(super) fn level(&mut self, a: &Art) {
        self.nav(3, 1);
        a.center(320., 53., 3., GOLD, "SYSTEM UPGRADE");
        a.center(
            320.,
            85.,
            1.,
            ICE,
            &format!("LEVEL {:02}    /    INSTALL ONE MOD", self.s.level + 1),
        );
        for i in 0..3 {
            let x = 58. + i as f32 * 178.;
            if self.moved && self.hit(x, 112., 168., 147.) {
                self.cursor = i
            }
            self.card(a, i, x, 112., 168., false);
            if self.ok && self.cursor == i
                || self.click(x, 112., 168., 147.)
                || key([K::Key1, K::Key2, K::Key3][i])
            {
                self.s.choose(i);
                self.s.sfx.play(Cue::Reward);
                self.cursor = 0;
                break;
            }
        }
        a.center(
            320.,
            286.,
            1.,
            DIM,
            "1 - 3   /   SELECT       ENTER   /   INSTALL       TAB   /   RIG",
        );
        if key(K::Tab) {
            self.stats()
        } else if key(K::Escape) {
            self.go(Pause)
        }
    }
    pub(super) fn market(&mut self, a: &Art) {
        self.nav(4, 1);
        self.header(
            a,
            "NIGHT MARKET",
            &format!("WAVE {:02} CLEAR     ${}", self.s.wave, self.s.money),
        );
        a.text(
            24.,
            54.,
            1.,
            DIM,
            "1-4 BUY   /   RMB OR F PIN   /   TAB INSPECT   /   SELECT RIG TWICE TO SELL",
        );
        for i in 0..4 {
            let x = 24. + i as f32 * 150.;
            let hit = self.hit(x, 71., 142., 147.);
            if self.moved && hit {
                self.cursor = i
            }
            let k = self.s.cards[i].id;
            if k != EMPTY.id
                && ((hit && m::is_mouse_button_pressed(MB::Right))
                    || (self.cursor == i && key(K::F)))
            {
                self.s.cards[i].lock ^= true;
                self.s.sfx.play(Cue::Menu)
            }
            self.card(a, i, x, 71., 142., true);
            if k != EMPTY.id
                && (self.click(x, 71., 142., 147.)
                    || key([K::Key1, K::Key2, K::Key3, K::Key4][i])
                    || self.ok && self.cursor == i)
            {
                self.sell = None;
                if self.s.buy(i) {
                    self.s.sfx.play(Cue::Reward)
                } else if self.s.money < self.s.cards[i].cost {
                    self.say("SHORT ON CASH")
                } else {
                    self.say("RIG FULL / SELL AN ARM BELOW")
                }
            }
        }
        for i in 0..4 {
            let x = 24. + i as f32 * 150.;
            panel(
                x,
                229.,
                142.,
                39.,
                if self.sell == Some(i) { RED } else { 0x496787 },
            );
            if let Some(r) = self.s.rigs.get(i).copied() {
                weapon(r.k, vec2(x + 18., 249.), -0.6, 1.2);
                a.text(x + 37., 238., 1., ICE, ARMS[r.k].name);
                a.text(
                    x + 37.,
                    252.,
                    1.,
                    if self.sell == Some(i) { RED } else { GOLD },
                    &if self.sell == Some(i) {
                        format!("SELL +${} ?", r.sell_price())
                    } else {
                        format!("TIER {} / {}", r.tier, MAX_TIER)
                    },
                );
                if self.click(x, 229., 142., 39.) || key([K::Key5, K::Key6, K::Key7, K::Key8][i]) {
                    if self.s.rigs.len() == 1 {
                        self.say("KEEP ONE ARM")
                    } else if self.sell == Some(i) {
                        self.s.sell(i);
                        self.sell = None;
                        self.s.sfx.play(Cue::Menu)
                    } else {
                        self.sell = Some(i)
                    }
                }
            } else {
                a.center(x + 71., 245., 1., DIM, "+ EMPTY SLOT")
            }
        }
        let next = self.s.wave;
        a.text(
            24.,
            281.,
            1.,
            CY,
            &format!(
                "HP {:.0}/{}   LV {}   NEXT / {}",
                self.s.hp, self.s.max, self.s.level, WAVES[next].name
            ),
        );
        if self.click(277., 273., 339., 24.) || key(K::B) {
            self.s.risk ^= true;
            self.s.sfx.play(Cue::Menu)
        }
        let col = if self.s.risk { RED } else { GOLD };
        panel(277., 273., 339., 23., col);
        a.center(
            446.,
            281.,
            1.,
            col,
            &format!(
                "B [{}] {}  /  +${BOUNTY_CASH} +1 PETAL",
                if self.s.risk { "ON" } else { "OFF" },
                RISKS[self.s.contract(next + 1)]
            ),
        );
        for (i, (x, w, c, label)) in [
            (24., 169., CY, format!("R  REROLL  ${}", self.s.price())),
            (203., 159., ICE, "TAB  RIG".into()),
            (372., 244., GOLD, format!("SPACE  /  WAVE {:02}", next + 1)),
        ]
        .into_iter()
        .enumerate()
        {
            let hover = self.hit(x, 304., w, 32.);
            panel(x, 304., w, 32., c);
            if hover || i == 2 {
                rect(x, 304., w, 32., c)
            }
            a.center(
                x + w / 2.,
                315.,
                1.5,
                if hover || i == 2 { INK } else { c },
                &label,
            );
            if self.click(x, 304., w, 32.) || key([K::R, K::Tab, K::Space][i]) {
                match i {
                    0 => {
                        if self.s.money < self.s.price() {
                            self.say("SHORT ON CASH")
                        } else {
                            self.s.roll(false);
                            self.s.sfx.play(Cue::Menu)
                        }
                    }
                    1 => self.stats(),
                    _ => {
                        self.s.next();
                        self.sell = None;
                        self.cursor = 0
                    }
                }
            }
        }
        if key(K::Escape) {
            self.go(Pause)
        }
    }
}
