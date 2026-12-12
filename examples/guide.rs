//! Generate static HTML from the game catalogs. No server-side runtime.
use static_bloom::{
    art::{glyph, ACTOR_RECTS},
    data::*,
    game::Run,
};
use std::{fmt::Write, fs, path::Path};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PAGES: [(&str, &str); 5] = [
    ("index", "Play"),
    ("characters", "Characters"),
    ("weapons", "Weapons"),
    ("upgrades", "Upgrades"),
    ("waves", "Waves & bosses"),
];

fn title(name: &str) -> String {
    name.split_whitespace()
        .map(|s| format!("{}{}", &s[..1], s[1..].to_ascii_lowercase()))
        .collect::<Vec<_>>()
        .join(" ")
}
fn id(name: &str) -> String {
    name.to_ascii_lowercase().replace(' ', "-")
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// Trace the same five-by-seven glyphs used by the title screen.
fn logo() -> String {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 278 127" role="img" aria-label="Static Bloom">"##,
    );
    for (text, y, step, color) in [("STATIC", 1, 7, "#edfbff"), ("BLOOM", 60, 9, "#ffd846")] {
        let mut path = String::new();
        for (i, c) in text.bytes().enumerate() {
            for (row, bits) in glyph(c).iter().enumerate() {
                let mut col = 0;
                while col < 5 {
                    if bits & (16 >> col) == 0 {
                        col += 1;
                        continue;
                    }
                    let start = col;
                    while col < 5 && bits & (16 >> col) != 0 {
                        col += 1;
                    }
                    let x = (6 * i + start) * step + (6 - row) * 2;
                    let top = y + row * step;
                    let w = (col - start) * step + 2;
                    write!(path, "M{x} {top}h{w}v{step}h-{w}z").unwrap();
                }
            }
        }
        write!(svg,r##"<path fill="#ff3157" transform="translate(2 3)" d="{path}"/><path fill="{color}" d="{path}"/>"##).unwrap();
    }
    svg.push_str("</svg>");
    svg
}

fn sprite(k: usize) -> String {
    let (x, y, w, h) = ACTOR_RECTS[k];
    format!(
        r#"<svg class="sprite" aria-hidden="true" viewBox="0 0 {w} {h}"><svg width="{w}" height="{h}" overflow="hidden"><image href="cast.png" x="-{x}" y="-{y}" width="1254" height="1254"/></svg></svg>"#
    )
}
fn link(page: &str, label: &str) -> String {
    format!(
        r#"<a href="{page}.html#{}">{}</a>"#,
        id(label),
        title(label)
    )
}

fn home() -> String {
    let mut roster = String::new();
    for (i, role) in ROLES.iter().enumerate() {
        let name = NAMES[i];
        let color = COLORS[i];
        write!(roster,r##"<a href="characters.html#{}" style="--accent:#{color:06x}">{}<strong>{}</strong><small>{}</small></a>"##,id(name),sprite(i),title(name),title(role.0)).unwrap();
    }
    include_str!("../site/home.html").replace("@roster", &roster)
}

fn characters() -> String {
    let tips: [&str; ROLES.len()]=[
        "Keep both starting weapon types. Twin Core adds 30% damage to a mixed rig, and Hot Swap lets you dash straight into a second volley.",
        "Circle the pack so Moon Edge catches enemies on the turn. A kill inside 86 units cuts 0.105 s from your dash cooldown. Blood Loop rewards the same close kills.",
        "Take Cold Snap and Black Ice. Once you have three ranged weapons and no melee weapons, Focus adds 20% damage against elites, bosses and distant targets.",
        "End a dash at the edge of the crowd. Ramjet adds a second blast, while Sink helps offset its longer cooldown.",
        "Stay close enough for several pellets to land. Each critical hit has a 5% chance to earn a credit. Wild Card doubles critical damage inside 75 units.",
        "Use Halo to slow a crowd, then trigger Bloom to heal. Relay fills your meter at the Tap. Spend your first charge before claiming it.",
    ];
    let mut out = String::from(
        r#"<p class="intro">Three runners start unlocked. Spend petals to recruit the others, or try anyone in Daily Signal.</p><div class="roster">"#,
    );
    for (i, &(role, trait_a, trait_b)) in ROLES.iter().enumerate() {
        let run = Run::new(i, 0, 0, 42, false);
        let gear = run
            .rigs
            .iter()
            .map(|r| link("weapons", ARMS[r.k].name))
            .collect::<Vec<_>>()
            .join(" + ");
        let unlock = match COST[i] {
            0 => "Unlocked".to_string(),
            cost => format!("{cost} petals"),
        };
        let name = NAMES[i];
        let color = COLORS[i];
        write!(out,r##"<article class="runner" id="{}" style="--accent:#{color:06x}"><div class="portrait">{}<small>{unlock}</small></div><div><small>{}</small><h2>{}</h2><p>{gear}</p><ul><li>{}</li><li>{}</li></ul></div><p class="tip">{}</p></article>"##,id(name),sprite(i),title(role),title(name),escape(trait_a),escape(trait_b),tips[i]).unwrap()
    }
    out.push_str("</div>");
    out
}

fn weapons() -> String {
    let mut out = String::from(include_str!("../site/weapons.html"));
    // The same neutral base calculation as the shop, before runner or item bonuses.
    let run = Run::new(1, 0, 0, 42, false);
    for (k, arm) in ARMS.iter().enumerate() {
        let class = if melee(k) { "Melee" } else { "Ranged" };
        let count = match arm.attack {
            Attack::Volley { count, .. } => count,
            _ => 1,
        };
        let damage = (1..=MAX_TIER)
            .map(|tier| {
                let raw = run.base(k, tier) / if melee(k) { run.blade } else { run.gun };
                let value = format!("{raw:.2}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned();
                if count > 1 {
                    format!("{value} × {count}")
                } else {
                    value
                }
            })
            .collect::<Vec<_>>();
        let x = (k % 4) * 216;
        let y = (k / 4) * 132;
        let height = WEAPON_COUNT.div_ceil(4) * 132;
        write!(out,r##"<article class="arm" id="{}" data-kind="{class}" style="--accent:#{:06x}">
        <svg class="gun" aria-hidden="true" viewBox="{x} {y} 216 132"><image href="arms.png" width="864" height="{height}"/></svg>
        <div><small>{class}</small><h2>{}</h2><p>{}</p></div>
        <dl><div><dt>Damage</dt><dd data-tiers="{}">{}</dd></div><div><dt>Cooldown</dt><dd>{:.2} s</dd></div><div><dt>Reach</dt><dd>{}</dd></div></dl></article>"##,
        id(arm.name),arm.c,title(arm.name),escape(arm.desc),damage.join("|"),damage[0],arm.cd,arm.reach).unwrap()
    }
    out.push_str("</div>");
    out
}

fn upgrades() -> String {
    let mut out = String::from(
        r##"<p class="intro">Stack augments, install unique cyberware and choose one core at each of the first two boss gates. A boot chip carries over between runs.</p>
    <div class="tools"><nav class="jump" aria-label="Upgrade categories"><a href="#augments">Augments</a><a href="#cyberware">Cyberware</a><a href="#cores">Boss cores</a><a href="#chips">Boot chips</a></nav>
    <input type="search" hidden placeholder="Find a name or effect" aria-label="Search upgrades"></div><p id="result" role="status"></p>"##,
    );
    for (anchor,label,hint,rows) in [
        ("augments","Augments","Each copy adds its effect again. Pick one of three offers when you level up.",MODS.iter().map(|&(n,d)|(n,d.to_string())).collect::<Vec<_>>()),
        ("cyberware","Cyberware","Find these in the Night Market or every third draft while unowned implants remain.",CYBER.iter().map(|&(n,d,e)|(n,format!("{d} {e}"))).collect()),
        ("cores","Boss cores","Pick one after wave 4 and another after wave 8. Each has a tradeoff.",CORES.iter().enumerate().map(|(i,&(n,d,e,cost,_))|{
            let wave=WAVES.iter().position(|w|w.core_start.is_some_and(|j|(j..j+3).contains(&i))).unwrap()+1;
            (n,format!("Wave {wave} · {} {} · {}",d.to_lowercase(),e.to_lowercase(),cost.to_lowercase()))
        }).collect()),
        ("chips","Boot chips","Unlock permanently in the Chip Lab. Equip one before a run. Daily Signal always uses Sprout.",CHIPS.iter().map(|&(n,d,cost)|{
            let price=if cost==0 {"Free".to_string()} else {format!("{cost} petals")};
            (n,format!("{price} · {}",d.to_lowercase()))
        }).collect())
    ] {
        write!(out,r#"<section class="gear" id="{anchor}"><h2>{label}</h2><p>{hint}</p><dl>"#).unwrap();
        for (n,effect) in rows {
            write!(out,r#"<div id="{}"><dt>{}</dt><dd>{}</dd></div>"#,id(n),title(n),escape(&effect)).unwrap();
        }
        out.push_str("</dl></section>")
    }
    out
}

fn waves() -> String {
    let mut out = String::from(
        r##"<p class="intro">Survive the timer and defeat any boss still standing. Dash across striped rails and leave circles before the outer ring closes. Bounties can change these patterns.</p>
    <nav class="jump" aria-label="Encounters"><a href="#districts">Wave order</a><a href="#bosses">Bosses</a><a href="#enemies">Enemies</a></nav>
    <div class="districts" id="districts">"##,
    );
    for (area, label) in AREAS.iter().enumerate() {
        write!(out, "<section><h2>{}</h2><ol>", title(label)).unwrap();
        for (i, w) in WAVES.iter().enumerate().filter(|(_, w)| w.area == area) {
            let hazard = match w.hazards {
                Pattern::Off => "No hazards".to_string(),
                Pattern::Strikes => "Orbital strikes".to_string(),
                Pattern::Rails(1) => "Single rail".to_string(),
                Pattern::Rails(n) => format!("{n} rails"),
            };
            let boss = w
                .boss
                .map(|k| format!(" · {}", link("waves", NAMES[k])))
                .unwrap_or_default();
            write!(
                out,
                "<li><b>{:02}</b><div>{}<small>{hazard}{boss}</small></div><span>{} s</span></li>",
                i + 1,
                title(w.name),
                w.seconds
            )
            .unwrap()
        }
        out.push_str("</ol></section>")
    }
    out.push_str("</div>");
    let tactics:[&str;ENEMIES.len()]=[
        "The basic pursuer. Curve around a group to line up a piercing shot.",
        "Weaves while closing in. Keep moving across its path.",
        "Slow, durable and heavy on contact. Keep a lane open to dash past it.",
        "Stops to aim. Step off the dashed sight line before the shot. Elite Specters fire a spread.",
        "Stops nearby and leaves a mine. Leave the marked circle immediately.",
        "Locks its heading before rushing. Move sideways after the arrow appears.",
        "Heals nearby allies. Close the distance while it circles the crowd.",
        "Sidestep the charge and leave its landing circle. Look for gaps in the ten-shot ring.",
        "Alternates fast and slow shots in each ring. Keep moving to leave the mark under your feet.",
        "Watch for the charge between volleys. Move out of the landing blast, then cross the next ring with a dash or clear it with Bloom.",
    ];
    for (anchor, label, range) in [
        ("bosses", "Bosses", FIRST_BOSS..NAMES.len()),
        ("enemies", "Enemies", FIRST_ENEMY..FIRST_BOSS),
    ] {
        write!(
            out,
            r#"<section id="{anchor}"><h2>{label}</h2><div class="foes">"#
        )
        .unwrap();
        for k in range {
            let name = NAMES[k];
            write!(
                out,
                r#"<article id="{}">{}<div><h3>{}</h3><p>{}</p></div></article>"#,
                id(name),
                sprite(k),
                title(name),
                tactics[k - FIRST_ENEMY]
            )
            .unwrap()
        }
        out.push_str("</div></section>");
    }
    out
}

fn main() -> std::io::Result<()> {
    let root = Path::new("target/guide");
    fs::create_dir_all(root)?;
    for src in [
        "assets/cast.png",
        "assets/title.png",
        "docs/combat.png",
        "docs/arms.png",
        "site/style.css",
        "site/guide.js",
        "site/bloom.svg",
    ] {
        fs::copy(src, root.join(Path::new(src).file_name().unwrap()))?;
    }
    fs::write(root.join("logo.svg"), logo())?;
    for (page, label) in PAGES {
        let nav = PAGES
            .map(|(slug, name)| {
                let selected = if slug == page {
                    r#" aria-current="page""#
                } else {
                    ""
                };
                let text = if slug == "waves" { "Waves" } else { name };
                format!(r#"<a href="{slug}.html"{selected}>{}</a>"#, escape(text))
            })
            .join("");
        let body = match page {
            "index" => home(),
            "characters" => characters(),
            "weapons" => weapons(),
            "upgrades" => upgrades(),
            "waves" => waves(),
            _ => unreachable!(),
        };
        let html = include_str!("../site/template.html")
            .replace("@nav", &nav)
            .replace(
                "@heading",
                if page == "index" {
                    ""
                } else {
                    r#"<div class="wrap heading"><h1>@label</h1></div>"#
                },
            )
            .replace("@page", page)
            .replace("@label", &escape(label))
            .replace("@body", &body)
            .replace("@version", VERSION);
        fs::write(root.join(format!("{page}.html")), html)?;
    }
    Ok(())
}
