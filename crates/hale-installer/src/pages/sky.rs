//! The evening or the morning behind every page: the sky, the sea below it, and the light around the ring.
//! It is the wallpaper of Tan, worked out for the size of the screen.

use std::cell::RefCell;
use std::rc::Rc;

use hale_ui::prelude::*;
use hale_ui::{Color, Picture};

/// The screen the drafts were made for. Hills and stars grow with its height.
const DRAFT: (f32, f32) = (1440.0, 900.0);
/// The horizon on it.
const LINE: f32 = 660.0;
/// The ring on it.
const RING: f32 = 250.0;
/// How far the light around the ring reaches, as a part of the ring.
const REACH: f32 = 372.0 / RING;

/// Middle and radius of every star of the draft.
const STARS: [(f32, f32, f32); 10] = [
    (300.0, 90.0, 1.6),
    (860.0, 120.0, 1.8),
    (930.0, 260.0, 1.2),
    (1080.0, 80.0, 1.5),
    (1210.0, 190.0, 1.9),
    (1340.0, 110.0, 1.3),
    (820.0, 40.0, 1.2),
    (1010.0, 360.0, 1.3),
    (1390.0, 300.0, 1.5),
    (790.0, 520.0, 1.2),
];

/// The bars of light on the water: distance below the horizon, and width.
const GLITTER: [(f32, f32); 6] =
    [(12.0, 430.0), (30.0, 300.0), (50.0, 360.0), (74.0, 220.0), (100.0, 270.0), (122.0, 150.0)];

struct Light {
    sea: [Color; 2],
    halo: Color,
    ticks: Color,
    glitter: Color,
    hills: Color,
    stars: Option<Color>,
}

fn light(mood: Mood) -> Light {
    let c = |hex: u32, a: u8| Color::rgba((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, a);
    if mood == Mood::Day {
        Light {
            sea: [c(0xEE8573, 255), c(0xA63F58, 255)],
            halo: c(0xFFF3DC, 217),
            ticks: c(0x7E2A48, 140),
            glitter: c(0xFFE9D2, 178),
            hills: c(0x7E2A48, 204),
            stars: None,
        }
    } else {
        Light {
            sea: [c(0x5A2338, 255), c(0x120914, 255)],
            halo: c(0xFF9E7A, 107),
            ticks: c(0xF6C9B8, 140),
            glitter: c(0xFFC9A8, 107),
            hills: c(0x0D0610, 255),
            stars: Some(c(0xF6C9B8, 204)),
        }
    }
}

/// What was painted, for the sizes and moods that are in use. Pages move across it in every frame, so it is
/// kept as pixels.
#[derive(Default)]
pub struct Skies {
    skies: RefCell<Vec<Kept>>,
    halos: RefCell<Vec<Kept>>,
}

struct Kept {
    size: (u32, u32),
    mood: Mood,
    picture: Rc<Picture>,
}

fn kept(
    all: &RefCell<Vec<Kept>>,
    size: (u32, u32),
    mood: Mood,
    paint: impl FnOnce() -> Option<Picture>,
) -> Option<Rc<Picture>> {
    let mut all = all.borrow_mut();
    if let Some(one) = all.iter().find(|k| k.size == size && k.mood == mood) {
        return Some(Rc::clone(&one.picture));
    }
    let picture = Rc::new(paint()?);
    all.retain(|k| k.size != size);
    // Sizes that are not in use any more, when monitors come and go.
    if all.len() >= 4 {
        all.remove(0);
    }
    all.push(Kept { size, mood, picture: Rc::clone(&picture) });
    Some(picture)
}

impl Skies {
    /// Sky and sea for the whole screen, with the horizon at `line`.
    #[must_use]
    pub fn sky(&self, env: &Env, line: f32) -> Option<Rc<Picture>> {
        let px = |v: f32| (v * env.scale).round() as u32;
        let (size, mood) = ((px(env.width), px(env.height)), env.mood);
        let (stops, line) = (env.sky(), line * env.scale);
        kept(&self.skies, size, mood, || Some(sky(size, line, stops, mood)))
    }

    /// The light around a ring of this radius, with the marks of the hours inside it.
    #[must_use]
    pub fn halo(&self, env: &Env, radius: f32) -> Option<Rc<Picture>> {
        let side = (2.0 * REACH * radius * env.scale).round() as u32;
        kept(&self.halos, (side, side), env.mood, || halo(side, env.mood))
    }
}

/// The light around the ring and what it leaves on the water, for a ring with its middle at `x` and `y`.
#[must_use]
pub fn glow<M: 'static>(
    skies: &Skies,
    env: &Env,
    line: f32,
    x: f32,
    y: f32,
    radius: f32,
) -> Vec<Node<M>> {
    let mut all = Vec::new();
    if let Some(halo) = skies.halo(env, radius) {
        let half = halo.width() as f32 / env.scale / 2.0;
        // Above the horizon only; the picture may be higher than the screen.
        let (left, top) = (x - half, y - half);
        all.push(stack([picture(&halo).shift(left, top)]).width(env.width).height(line).clip());
    }
    let (zoom, ink) = (radius / RING, Ink::Raw(light(env.mood).glitter));
    for (below, wide) in GLITTER {
        let (wide, high) = ((wide * zoom).round(), (4.0 * zoom).round().max(2.0));
        let bar = space().width(wide).height(high).radius(high / 2.0).back(ink);
        all.push(stack([bar]).shift((x - wide / 2.0).round(), (line + below * zoom).round()));
    }
    all
}

/// Fine noise hides the steps of eight bits, which would be stripes in a dark sky.
fn noise(x: f32, y: f32) -> f32 {
    (52.982_918 * (0.067_110_56 * x + 0.005_837_15 * y).fract()).fract()
}

fn floats(c: Color) -> [f32; 3] {
    [c.r, c.g, c.b].map(f32::from)
}

fn mix(from: [f32; 3], to: [f32; 3], share: f32) -> [f32; 3] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * share)
}

/// How far a hill rises above the horizon at every column, in units of the draft from its own side.
fn hill(curves: &[[(f32, f32); 4]], zoom: f32) -> Vec<f32> {
    let long = curves.iter().flatten().fold(0.0_f32, |most, p| most.max(p.0));
    let mut high = vec![0.0; (long * zoom).ceil() as usize + 1];
    for [a, b, c, d] in curves {
        for n in 0..=800 {
            let t = n as f32 / 800.0;
            let s = 1.0 - t;
            let at = |f: fn(&(f32, f32)) -> f32| {
                s * s * s * f(a)
                    + 3.0 * s * s * t * f(b)
                    + 3.0 * s * t * t * f(c)
                    + t * t * t * f(d)
            };
            let (x, y) = (at(|p| p.0) * zoom, at(|p| p.1) * zoom);
            if let Some(one) = high.get_mut(x as usize) {
                *one = y.max(0.0);
            }
        }
    }
    // A column between two points takes the one beside it.
    for x in 1..high.len() {
        if high[x] == 0.0 {
            high[x] = high[x - 1];
        }
    }
    high
}

fn sky(size: (u32, u32), line: f32, stops: [Color; 3], mood: Mood) -> Picture {
    let (width, height) = (size.0 as f32, size.1 as f32);
    let (light, zoom, stops) = (light(mood), height / DRAFT.1, stops.map(floats));
    let sea = light.sea.map(floats);
    let left = hill(
        &[
            [(0.0, 22.0), (60.0, 36.0), (120.0, 42.0), (190.0, 28.0)],
            [(190.0, 28.0), (260.0, 14.0), (310.0, 6.0), (400.0, 0.0)],
        ],
        zoom,
    );
    let right = hill(
        &[
            [(0.0, 40.0), (90.0, 64.0), (170.0, 50.0), (250.0, 30.0)],
            [(250.0, 30.0), (330.0, 10.0), (380.0, 4.0), (460.0, 0.0)],
        ],
        zoom,
    );
    let hills = (floats(light.hills), f32::from(light.hills.a) / 255.0);
    let stars: Vec<(f32, f32, f32)> = STARS
        .iter()
        .filter(|_| light.stars.is_some())
        .map(|(x, y, r)| (x / DRAFT.0 * width, y / LINE * line, r * zoom.max(0.8)))
        .collect();
    let star = light.stars.map_or(([0.0; 3], 0.0), |c| (floats(c), f32::from(c.a) / 255.0));
    let paint = move |x: u32, y: u32, out: &mut [u32]| {
        let middle = y as f32 + 0.5;
        let ground = if middle < line {
            let part = middle / line;
            if part < 0.55 {
                mix(stops[0], stops[1], part / 0.55)
            } else {
                mix(stops[1], stops[2], (part - 0.55) / 0.45)
            }
        } else {
            mix(sea[0], sea[1], (middle - line) / (height - line).max(1.0))
        };
        let near: Vec<_> =
            stars.iter().filter(|(_, sy, r)| (middle - sy).abs() <= r + 1.0).collect();
        for (n, pixel) in out.iter_mut().enumerate() {
            let column = x as usize + n;
            let across = column as f32 + 0.5;
            let mut color = ground;
            for (sx, sy, r) in &near {
                let seen = (r - (across - sx).hypot(middle - sy) + 0.5).clamp(0.0, 1.0);
                color = mix(color, star.0, seen * star.1);
            }
            if middle < line {
                let from_right = (width - across) as usize;
                let high = left.get(column).copied().unwrap_or(0.0);
                let high = high.max(right.get(from_right).copied().unwrap_or(0.0));
                let seen = (high - (line - middle) + 0.5).clamp(0.0, 1.0);
                color = mix(color, hills.0, if high > 0.0 { seen * hills.1 } else { 0.0 });
            }
            let grain = noise(across, middle);
            let [r, g, b] = color.map(|c| (c + grain).clamp(0.0, 255.0) as u32);
            *pixel = 0xFF00_0000 | r << 16 | g << 8 | b;
        }
    };
    Picture::painted(size.0, size.1, paint).kept()
}

/// Nothing up to half of its reach, strongest just outside the ring, and gone at the end. Inside the ring
/// stand the 24 hours, those of the quarters a little longer.
fn halo(side: u32, mood: Mood) -> Option<Picture> {
    let light = light(mood);
    let half = side as f32 / 2.0;
    let unit = half / (REACH * RING);
    let mut rgba = Vec::with_capacity(side as usize * side as usize * 4);
    for y in 0..side {
        for x in 0..side {
            let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
            let far = dx.hypot(dy);
            let part = far / half;
            let strong = if part < 0.68 { (part - 0.5) / 0.18 } else { (1.0 - part) / 0.32 };
            let glow = f32::from(light.halo.a) * strong.clamp(0.0, 1.0);
            let mark = tick(dx, dy, far, unit) * f32::from(light.ticks.a);
            // The mark lies on the light.
            let a = mark + glow * (1.0 - mark / 255.0);
            let part = if a > 0.0 { mark / a } else { 0.0 };
            let mix = |glow: u8, mark: u8| {
                (f32::from(glow) + (f32::from(mark) - f32::from(glow)) * part).round() as u8
            };
            let (on, under) = (light.ticks, light.halo);
            let a = if a > 0.0 { a + noise(x as f32, y as f32) } else { 0.0 };
            let a = a.clamp(0.0, 255.0) as u8;
            rgba.extend([mix(under.r, on.r), mix(under.g, on.g), mix(under.b, on.b), a]);
        }
    }
    Picture::from_rgba(side, side, &rgba)
}

/// How much of a pixel belongs to the mark of an hour. In a small ring the marks stay long enough to be seen
/// as lines.
fn tick(dx: f32, dy: f32, far: f32, unit: f32) -> f32 {
    let outer = (RING - 20.0) * unit;
    let short = (7.0 * unit).max(4.5);
    if far > outer + 1.0 || far < outer - 2.0 * short - 1.0 {
        return 0.0;
    }
    let hour = dy.atan2(dx) / std::f32::consts::TAU * 24.0;
    let nearest = hour.round();
    let long = if (nearest as i32).rem_euclid(6) == 0 { 2.0 * short } else { short };
    let aside = ((hour - nearest) / 24.0 * std::f32::consts::TAU).sin().abs() * far;
    let across = (unit.max(0.7) - aside + 0.5).clamp(0.0, 1.0);
    let along = (outer - far + 0.5).min(far - (outer - long) + 0.5).clamp(0.0, 1.0);
    across * along
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_begins_inside_the_ring_and_ends_far_outside() {
        for mood in [Mood::Night, Mood::Day] {
            assert!(halo(200, mood).is_some());
        }
        assert_eq!(tick(0.0, 0.0, 0.0, 1.0), 0.0);
        assert!(tick(224.0, 0.0, 224.0, 1.0) > 0.9);
    }

    #[test]
    fn every_hour_is_a_line_in_the_smallest_ring_too() {
        // The ring beside the sheet at 1366 by 768.
        let unit = 141.0 / RING;
        let mut hours = [0.0; 24];
        for (x, y) in (-141..141).flat_map(|x| (-141..141).map(move |y| (x, y))) {
            let (dx, dy) = (x as f32 + 0.5, y as f32 + 0.5);
            let hour = (dy.atan2(dx) / std::f32::consts::TAU * 24.0).round() as i32;
            hours[hour.rem_euclid(24) as usize] += tick(dx, dy, dx.hypot(dy), unit);
        }
        assert!(hours.iter().all(|seen| *seen > 4.0), "{hours:?}");
    }

    #[test]
    fn hills_have_no_holes() {
        let high = hill(&[[(0.0, 10.0), (10.0, 20.0), (20.0, 20.0), (30.0, 0.0)]], 7.0);
        assert!(high[..200].iter().all(|h| *h > 0.0));
    }
}
