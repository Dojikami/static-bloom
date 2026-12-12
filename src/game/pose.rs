use super::*;
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub(crate) fn swing(u: f32) -> f32 {
    1. - (1. - u * 1.58).max(0.).powi(2)
}
// Keep the pose on the simulation clock, including during hit stop. Follow the
// shortest arc to the next target and drift back into formation more slowly.
pub(super) fn pose(rigs: &mut [Slot], t: f32) {
    let count = rigs.len();
    for (i, b) in rigs.iter_mut().enumerate() {
        let k = b.k;

        let u = 1. - (b.fire / animation_time(k)).clamp(0., 1.);
        let rest = t * 0.9 + i as f32 * TAU / count as f32;
        let side = if b.reverse { -1. } else { 1. };
        let release = ease((u - 0.52) / 0.48);
        let kick = (1. - u * 2.2).max(0.).powi(2);
        let mut reach = 20.;
        let mut angle = b.aim;
        let mut facing = angle;
        let idle = if melee(k) { rest + 1.25 } else { b.aim };
        match (k, ARMS[k].attack) {
            (arm_id::MOON_EDGE | arm_id::RED_THREAD | arm_id::STING, Attack::Sweep(extent)) => {
                angle += side * extent * (2. * swing(u) - 1.);
                facing = angle + side * 0.48;
                reach += 10. * (u * PI).sin()
            }
            (arm_id::FAULT_LINE, _) => {
                angle -= side * kick * 0.85;
                facing = angle - side * kick * 0.52;
                reach += 12. * (1. - kick)
            }
            (arm_id::LANCER, _) => reach += 31. * (PI * (u * 1.6).min(1.)).sin(),
            (arm_id::HALO | arm_id::RIPTIDE, _) => {
                facing = t * 2. + swing(u) * TAU;
                reach += 5. * (u * PI).sin()
            }
            _ => {
                let power = match k {
                    arm_id::BUCKSHOT | arm_id::LONGSHOT | arm_id::FIREWORK => 1.,
                    arm_id::NEEDLER => 0.25,
                    _ => 0.54,
                };
                reach -= kick * 5. * power;
                facing -= kick * 0.34 * power * angle.cos().signum()
            }
        }
        let mix = |a: f32, b: f32| a + ((b - a + PI).rem_euclid(TAU) - PI) * release;
        angle = mix(angle, rest);
        facing = mix(
            facing,
            if matches!(k, arm_id::HALO | arm_id::RIPTIDE) {
                t * 2.
            } else {
                idle
            },
        );

        let follow = |from: f32, to: f32| {
            let delta = (to - from + PI).rem_euclid(TAU) - PI;
            let speed = if u < 0.55 { 0.79 } else { 0.26 };
            (from + (delta * speed).clamp(-0.98, 0.98)).rem_euclid(TAU)
        };
        b.orbit = follow(b.orbit, angle);
        b.facing = follow(b.facing, facing);
        b.radius = reach + (19. - reach) * release;
    }
}
