//! Procedural galaxy backdrop: gradient, spiral arms, nebula texture, stars, planets.
//! Everything is generated at startup, so the game ships with zero image assets.

use macroquad::prelude::*;
use std::f32::consts::TAU;

use crate::rng::Rng;

const TILE: f32 = 2_900.0;

pub struct Star {
    pos: Vec2,
    size: f32,
    color: Color,
    phase: f32,
    speed: f32,
    parallax: f32,
    bright: bool,
}

pub struct GalaxyDot {
    pos: Vec2,
    size: f32,
    color: Color,
}

pub struct Planet {
    pos: Vec2,
    radius: f32,
    dark: Color,
    light: Color,
    ring: bool,
}

pub struct Background {
    stars: Vec<Star>,
    galaxy: Vec<GalaxyDot>,
    planets: Vec<Planet>,
    nebula: Texture2D,
}

impl Background {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);

        let mut stars = Vec::with_capacity(380);
        for layer in 0..3 {
            let count = [170, 130, 80][layer];
            let parallax = [0.10, 0.26, 0.52][layer];
            let size_range = [(0.7, 1.4), (1.0, 2.0), (1.6, 3.0)][layer];
            for _ in 0..count {
                let color = match rng.usize(6) {
                    0 => Color::new(1.0, 0.82, 0.92, 1.0),
                    1 => Color::new(0.62, 0.85, 1.0, 1.0),
                    2 => Color::new(0.80, 0.72, 1.0, 1.0),
                    _ => Color::new(0.96, 0.98, 1.0, 1.0),
                };
                stars.push(Star {
                    pos: vec2(rng.range(0.0, TILE), rng.range(0.0, TILE)),
                    size: rng.range(size_range.0, size_range.1),
                    color,
                    phase: rng.range(0.0, TAU),
                    speed: rng.range(0.6, 2.4),
                    parallax,
                    bright: layer == 2 && rng.chance(0.18),
                });
            }
        }

        let mut galaxy = Vec::with_capacity(1_100);
        // Four spiral arms built from individual star specks.
        for arm in 0..4 {
            for i in 0..220 {
                let t = i as f32 / 220.0;
                let angle = arm as f32 * TAU / 4.0
                    + t * 4.9
                    + rng.range(-0.20, 0.20);
                let radius = 45.0 + t * 1_050.0 * rng.range(0.88, 1.12);
                let color = if t < 0.18 {
                    Color::new(1.0, 0.86, 0.62, 0.50)
                } else if t < 0.55 {
                    Color::new(0.96, 0.58, 0.92, 0.40)
                } else {
                    Color::new(0.52, 0.66, 1.0, 0.34)
                };
                galaxy.push(GalaxyDot {
                    pos: vec2(angle.cos(), angle.sin()) * radius,
                    size: rng.range(0.9, 2.3) * (1.0 - t * 0.35),
                    color,
                });
            }
        }
        // Dense golden core.
        for _ in 0..240 {
            let angle = rng.range(0.0, TAU);
            let radius = rng.range(0.0, 120.0).sqrt() * 11.0;
            galaxy.push(GalaxyDot {
                pos: vec2(angle.cos(), angle.sin()) * radius,
                size: rng.range(1.0, 2.6),
                color: Color::new(1.0, 0.90, 0.70, rng.range(0.35, 0.75)),
            });
        }

        let mut planets = Vec::with_capacity(4);
        let palettes = [
            (
                Color::new(0.05, 0.10, 0.22, 1.0),
                Color::new(0.28, 0.72, 0.86, 1.0),
            ),
            (
                Color::new(0.20, 0.06, 0.16, 1.0),
                Color::new(0.94, 0.42, 0.62, 1.0),
            ),
            (
                Color::new(0.16, 0.10, 0.05, 1.0),
                Color::new(0.92, 0.66, 0.34, 1.0),
            ),
            (
                Color::new(0.06, 0.13, 0.10, 1.0),
                Color::new(0.38, 0.82, 0.62, 1.0),
            ),
        ];
        for (index, (dark, light)) in palettes.into_iter().enumerate() {
            planets.push(Planet {
                pos: vec2(
                    rng.range(0.0, TILE),
                    rng.range(0.0, TILE),
                ),
                radius: 46.0 + index as f32 * 22.0 + rng.range(0.0, 40.0),
                dark,
                light,
                ring: index % 2 == 0,
            });
        }

        let nebula = build_nebula_texture(seed as u32);

        Self {
            stars,
            galaxy,
            planets,
            nebula,
        }
    }

    pub fn draw(&self, camera: Vec2, time: f32) {
        let w = screen_width();
        let h = screen_height();

        // Deep-space gradient.
        let top = Color::new(0.006, 0.008, 0.030, 1.0);
        let mid = Color::new(0.018, 0.010, 0.060, 1.0);
        let bottom = Color::new(0.040, 0.012, 0.090, 1.0);
        let bands = 28;
        for i in 0..bands {
            let t = i as f32 / (bands - 1) as f32;
            let color = if t < 0.55 {
                mix_color(top, mid, t / 0.55)
            } else {
                mix_color(mid, bottom, (t - 0.55) / 0.45)
            };
            draw_rectangle(
                0.0,
                i as f32 * h / bands as f32,
                w,
                h / bands as f32 + 1.0,
                color,
            );
        }

        self.draw_galaxy(camera, time);
        self.draw_nebula(camera, time);
        self.draw_stars(camera, time);
        self.draw_planets(camera, time);
    }

    fn draw_galaxy(&self, camera: Vec2, time: f32) {
        let w = screen_width();
        let h = screen_height();
        let center = vec2(w * 0.5, h * 0.5) - camera * 0.028;
        let scale = (w.max(h) / 1_500.0).clamp(0.8, 2.2) * 1.18;
        let rotation = time * 0.004;
        let (sin_r, cos_r) = rotation.sin_cos();

        // Core glow: stacked translucent disks.
        for i in (0..7).rev() {
            let t = (i + 1) as f32 / 7.0;
            let radius = 46.0 * scale + t * 190.0 * scale;
            let alpha = 0.020 + 0.022 * (1.0 - t);
            draw_circle(
                center.x,
                center.y,
                radius,
                Color::new(1.0, 0.78, 0.52, alpha),
            );
        }

        for dot in &self.galaxy {
            let p = center
                + vec2(
                    dot.pos.x * cos_r - dot.pos.y * sin_r,
                    dot.pos.x * sin_r + dot.pos.y * cos_r,
                ) * scale;
            if p.x < -12.0 || p.y < -12.0 || p.x > w + 12.0 || p.y > h + 12.0 {
                continue;
            }
            draw_circle(p.x, p.y, dot.size * scale, dot.color);
        }
    }

    fn draw_nebula(&self, camera: Vec2, time: f32) {
        let size = vec2(1_900.0, 1_300.0);
        let tints = [
            Color::new(0.72, 0.55, 1.0, 0.55),
            Color::new(0.36, 0.78, 1.0, 0.42),
            Color::new(1.0, 0.42, 0.82, 0.30),
        ];
        for (index, tint) in tints.iter().enumerate() {
            let offset = vec2(
                index as f32 * 1_150.0,
                index as f32 * 780.0 + 400.0,
            );
            let parallax = 0.045 + index as f32 * 0.025;
            let center = self.wrap(offset - camera * parallax);
            let rotation = (index as f32 * 1.7 + time * 0.003) * 0.35;
            draw_texture_ex(
                &self.nebula,
                center.x - size.x * 0.5,
                center.y - size.y * 0.5,
                *tint,
                DrawTextureParams {
                    dest_size: Some(size),
                    rotation,
                    pivot: Some(center),
                    ..Default::default()
                },
            );
        }
    }

    fn draw_stars(&self, camera: Vec2, time: f32) {
        let w = screen_width();
        let h = screen_height();
        for star in &self.stars {
            let p = self.wrap(star.pos - camera * star.parallax);
            if p.x < -8.0 || p.y < -8.0 || p.x > w + 8.0 || p.y > h + 8.0 {
                continue;
            }
            let twinkle = 0.42 + 0.58 * (0.5 + 0.5 * (time * star.speed + star.phase).sin());
            let color = Color::new(star.color.r, star.color.g, star.color.b, twinkle);
            draw_circle(p.x, p.y, star.size, color);
            if star.bright {
                let len = 3.0 + star.size * 2.2;
                draw_line(p.x - len, p.y, p.x + len, p.y, 1.0, alpha(color, 0.35));
                draw_line(p.x, p.y - len, p.x, p.y + len, 1.0, alpha(color, 0.35));
            }
        }
    }

    fn draw_planets(&self, camera: Vec2, time: f32) {
        for planet in &self.planets {
            let p = self.wrap(planet.pos - camera * 0.16);
            let margin = planet.radius * 2.2;
            if p.x < -margin
                || p.y < -margin
                || p.x > screen_width() + margin
                || p.y > screen_height() + margin
            {
                continue;
            }
            draw_planet(planet, p, time);
        }
    }

    fn wrap(&self, pos: Vec2) -> Vec2 {
        let center = vec2(screen_width() * 0.5, screen_height() * 0.5);
        let half = TILE * 0.5;
        vec2(
            (pos.x + half).rem_euclid(TILE) - half + center.x,
            (pos.y + half).rem_euclid(TILE) - half + center.y,
        )
    }
}

fn draw_planet(planet: &Planet, pos: Vec2, time: f32) {
    let radius = planet.radius;
    let light = vec2(-0.35, -0.45);

    if planet.ring {
        draw_ring(pos, radius * 1.75, radius * 0.48, 2.0, alpha(planet.light, 0.20));
    }

    draw_circle(pos.x, pos.y, radius, planet.dark);
    for i in 1..=14 {
        let t = i as f32 / 14.0;
        let center = pos - light * (1.0 - t) * radius * 0.55;
        draw_circle(center.x, center.y, radius * t, mix_color(planet.dark, planet.light, t));
    }

    // Terminator shadow.
    draw_circle(
        pos.x + radius * 0.32,
        pos.y + radius * 0.18,
        radius * 0.92,
        Color::new(0.0, 0.0, 0.02, 0.55),
    );

    // Thin atmosphere.
    draw_circle_lines(
        pos.x,
        pos.y,
        radius + 1.5,
        1.5,
        alpha(planet.light, 0.35),
    );

    if planet.ring {
        let wobble = (time * 0.05).sin() * 0.05;
        draw_ring_front(
            pos,
            radius * 1.75,
            radius * 0.48,
            2.5,
            alpha(planet.light, 0.32),
            wobble,
        );
    }
}

fn draw_ring(pos: Vec2, rx: f32, ry: f32, thickness: f32, color: Color) {
    let segments = 56;
    let mut prev = pos + vec2(rx, 0.0);
    for i in 1..=segments {
        let angle = i as f32 / segments as f32 * TAU;
        let next = pos + vec2(angle.cos() * rx, angle.sin() * ry);
        draw_line(prev.x, prev.y, next.x, next.y, thickness, color);
        prev = next;
    }
}

fn draw_ring_front(
    pos: Vec2,
    rx: f32,
    ry: f32,
    thickness: f32,
    color: Color,
    wobble: f32,
) {
    let segments = 40;
    let mut prev: Option<Vec2> = None;
    for i in 0..=segments {
        let angle = i as f32 / segments as f32 * TAU;
        if angle.sin() + wobble < 0.0 {
            prev = None;
            continue;
        }
        let next = pos + vec2(angle.cos() * rx, angle.sin() * ry);
        if let Some(previous) = prev {
            draw_line(previous.x, previous.y, next.x, next.y, thickness, color);
        }
        prev = Some(next);
    }
}

fn build_nebula_texture(seed: u32) -> Texture2D {
    let size = 512u32;
    let mut image = Image::gen_image_color(size as u16, size as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..size {
        for x in 0..size {
            let nx = x as f32 / size as f32;
            let ny = y as f32 / size as f32;
            let n = fbm(nx * 4.2, ny * 4.2, seed);
            let detail = fbm(nx * 9.0 + 11.0, ny * 9.0 + 7.0, seed.wrapping_add(31));
            let mask = ((n * 0.75 + detail * 0.25) - 0.47).max(0.0) / 0.53;
            let alpha = mask.powf(1.55) * 0.62;
            if alpha < 0.004 {
                continue;
            }
            let hue = fbm(nx * 2.0 + 41.0, ny * 2.0 + 13.0, seed.wrapping_add(77));
            let color = if hue < 0.42 {
                mix_color(
                    Color::new(0.20, 0.45, 1.0, alpha),
                    Color::new(0.72, 0.30, 1.0, alpha),
                    hue / 0.42,
                )
            } else if hue < 0.75 {
                mix_color(
                    Color::new(0.72, 0.30, 1.0, alpha),
                    Color::new(1.0, 0.35, 0.72, alpha),
                    (hue - 0.42) / 0.33,
                )
            } else {
                mix_color(
                    Color::new(1.0, 0.35, 0.72, alpha),
                    Color::new(0.35, 0.95, 0.95, alpha),
                    (hue - 0.75) / 0.25,
                )
            };
            image.set_pixel(x, y, color);
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    let mut value = 0.0;
    let mut amplitude = 0.5;
    let mut frequency = 1.0;
    for octave in 0..4 {
        value += value_noise(x * frequency, y * frequency, seed.wrapping_add(octave * 101)) * amplitude;
        amplitude *= 0.5;
        frequency *= 2.03;
    }
    value
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let xf = x - x0 as f32;
    let yf = y - y0 as f32;
    let u = smooth(xf);
    let v = smooth(yf);
    let a = hash(x0, y0, seed);
    let b = hash(x0 + 1, y0, seed);
    let c = hash(x0, y0 + 1, seed);
    let d = hash(x0 + 1, y0 + 1, seed);
    let ab = a + (b - a) * u;
    let cd = c + (d - c) * u;
    ab + (cd - ab) * v
}

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) as f32) / (u32::MAX as f32)
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

pub fn alpha(color: Color, a: f32) -> Color {
    Color::new(color.r, color.g, color.b, color.a * a)
}
