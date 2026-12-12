pub fn icon<const N: usize>(size: usize) -> [u8; N] {
    let mut rgba = [0; N];
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5) / size as f32 - 0.5;
            let dy = (y as f32 + 0.5) / size as f32 - 0.5;
            let r = dx.hypot(dy);
            let a = dy.atan2(dx);
            let i = (y * size + x) * 4;
            rgba[i..i + 4].copy_from_slice(&if r < 0.117 {
                [255, 220, 45, 255]
            } else if r < 0.18 {
                [9, 12, 23, 255]
            } else if r < 0.39 - 0.089 * (a * 5. + 1.57).sin() {
                [255, 54, 106, 255]
            } else if r < 0.5 {
                [9, 12, 23, 255]
            } else {
                [0; 4]
            })
        }
    }
    rgba
}
