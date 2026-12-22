// Fórmula y paletas de ios-tinted-icons, de gesteral (MIT, ver THIRD_PARTY.md)

pub type Stop = (f32, u32);

pub struct Tint {
    pub palette: Vec<Stop>,
    pub contrast: f32,
    pub lift: f32,
    pub brightness: f32,
}

impl Tint {
    pub fn new(style: &str, palette: &str, custom: u32, accent: u32, brightness: i32) -> Option<Self> {
        let (contrast, lift) = match style {
            "off" => return None,
            "pastel" => (0.4, 128.0),
            "dark" => (0.55, 22.0),
            _ => (0.78, 30.0),
        };
        let palette = match palette {
            "accent" => around(accent),
            "custom" => around(custom),
            name => named(name).to_vec(),
        };
        Some(Self { palette, contrast, lift, brightness: brightness.clamp(-50, 50) as f32 * 1.6 })
    }

    fn color_at(&self, position: f32) -> [f32; 3] {
        let position = position.clamp(0.0, 1.0);
        let last = self.palette.len() - 1;
        let next = self.palette.iter().position(|(at, _)| position <= *at).unwrap_or(last).max(1);
        let ((from, a), (to, b)) = (self.palette[next - 1], self.palette[next]);
        let t = (position - from) / (to - from);
        let (a, b) = (rgb(a), rgb(b));
        std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * t + self.brightness).clamp(0.0, 255.0))
    }
}

fn named(name: &str) -> &'static [Stop] {
    match name {
        "ice" => &[(0.0, 0x0A1628), (0.45, 0x3478BE), (0.75, 0x82C8F5), (1.0, 0xEBF8FF)],
        "midnight" => &[(0.0, 0x0A1230), (0.5, 0x3A58B8), (0.85, 0x9DB4F0), (1.0, 0xD4DEFF)],
        "ocean" => &[(0.0, 0x041C24), (0.5, 0x1E9AA8), (1.0, 0xDCFAFF)],
        "mint" => &[(0.0, 0x08201A), (0.5, 0x3CB496), (1.0, 0xE4FFF5)],
        "matcha" => &[(0.0, 0x141E0C), (0.5, 0x6E9A44), (0.85, 0xB8D49A), (1.0, 0xE2F0D2)],
        "aurora" => &[(0.0, 0x07222A), (0.45, 0x1E9C8E), (0.8, 0x8E9CF0), (1.0, 0xD8DCFF)],
        "lavender" => &[(0.0, 0x241C44), (0.5, 0x8A76D6), (0.85, 0xC8BBF5), (1.0, 0xE6DEFF)],
        "sakura" => &[(0.0, 0x341224), (0.5, 0xD45E8C), (0.85, 0xF2A6C4), (1.0, 0xFBD3E2)],
        "peach" => &[(0.0, 0x30140E), (0.5, 0xE0806A), (0.85, 0xF8BCA4), (1.0, 0xFFE0D2)],
        "rosegold" => &[(0.0, 0x2A1616), (0.5, 0xB87A72), (0.85, 0xE6BCB0), (1.0, 0xF6DED6)],
        "cyber" => &[(0.0, 0x1C0A36), (0.45, 0x9A38D8), (0.75, 0x4AA8F0), (1.0, 0xB8F0FF)],
        "gold" => &[(0.0, 0x241806), (0.5, 0xB8862A), (0.85, 0xE8C878), (1.0, 0xF8E6B8)],
        "graphite" => &[(0.0, 0x121214), (0.5, 0x5F6269), (1.0, 0xF0F2F5)],
        _ => named("ice"),
    }
}

fn around(color: u32) -> Vec<Stop> {
    let mix = |from: f32, to: f32| {
        rgb(color).iter().fold(0, |all, c| (all << 8) | (from + (c - from) * to + 0.5) as u32)
    };
    vec![(0.0, mix(0.0, 0.15)), (0.5, color), (1.0, mix(255.0, 0.12))]
}

fn rgb(color: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 255) as f32)
}

pub fn apply(tint: &Tint, pixels: &mut [u8]) {
    let mut histogram = [0usize; 256];
    let (mut total, mut colorfulness) = (0, 0);
    for p in pixels.chunks_exact(4).filter(|p| p[3] > 8) {
        histogram[brightness(p) as usize] += 1;
        total += 1;
        colorfulness += (p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2])) as usize;
    }

    let light: usize = histogram[201..].iter().sum();
    if total == 0 || (colorfulness < total * 14 && light * 100 < total * 8) {
        return;
    }

    let darkest = percentile(histogram.iter().enumerate(), total);
    let lightest = percentile(histogram.iter().enumerate().rev(), total);
    let range = lightest - darkest;

    for p in pixels.chunks_exact_mut(4).filter(|p| p[3] > 0) {
        let mut level = brightness(p);
        if range > 20.0 {
            level = (level - darkest) * 255.0 / range;
        }
        let [r, g, b] = tint.color_at((level * tint.contrast + tint.lift) / 255.0);
        p[..3].copy_from_slice(&[b as u8, g as u8, r as u8]);
    }
}

fn brightness(p: &[u8]) -> f32 {
    p[2] as f32 * 0.299 + p[1] as f32 * 0.587 + p[0] as f32 * 0.114
}

fn percentile<'a>(levels: impl Iterator<Item = (usize, &'a usize)>, total: usize) -> f32 {
    let mut seen = 0;
    for (level, count) in levels {
        seen += count;
        if seen * 50 >= total {
            return level as f32;
        }
    }
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ocean() -> Tint {
        Tint::new("soft", "ocean", 0, 0, 0).unwrap()
    }

    #[test]
    fn reads_the_mod_settings() {
        assert!(Tint::new("off", "ocean", 0, 0, 0).is_none());
        assert_eq!(ocean().color_at(0.5), [30.0, 154.0, 168.0]);
        assert_eq!(ocean().color_at(1.0), [220.0, 250.0, 255.0]);
        assert_eq!(Tint::new("soft", "custom", 0x64C8DE, 0, 0).unwrap().color_at(0.5), [100.0, 200.0, 222.0]);
        for name in ["ice", "midnight", "cyber", "graphite", "desconocida"] {
            Tint::new("dark", name, 0, 0, 50).unwrap().color_at(0.9);
        }
    }

    #[test]
    fn tints_from_dark_to_light_and_keeps_alpha() {
        let mut px = [0, 0, 90, 255, 200, 200, 255, 128, 1, 2, 3, 0];
        apply(&ocean(), &mut px);
        assert_eq!((px[3], px[7]), (255, 128));
        assert_eq!(px[8..], [1, 2, 3, 0]);
        assert!(px[0] > px[2]);
        assert!(px[4] > px[0]);
    }

    #[test]
    fn leaves_dark_gray_icons_alone() {
        let mut px = [60, 60, 60, 255, 90, 90, 90, 255];
        apply(&ocean(), &mut px);
        assert_eq!(px, [60, 60, 60, 255, 90, 90, 90, 255]);
    }
}
