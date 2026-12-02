//! World rendering. Every visual is drawn with simple shapes: no sprites required.

use macroquad::prelude::*;
use std::f32::consts::TAU;

use crate::background::{alpha, mix_color};
use crate::game::{
    BulletKind, EnemyKind, Game, PickupKind, Player, Stage, WeaponKind,
};

pub fn draw_world(game: &Game) {
    let zoom = game.zoom();
    let camera = Camera2D {
        target: game.player.pos + game.shake_offset,
        zoom: vec2(zoom, zoom),
        ..Default::default()
    };
    set_camera(&camera);

    draw_black_holes(game);
    draw_pickups(game);
    draw_aura(game);
    draw_enemies(game);
    draw_player(game);
    draw_orbit(game);
    draw_bullets(game);
    draw_enemy_bullets(game);
    draw_particles(game);
    draw_lightnings(game);
    draw_floating_texts(game);

    set_default_camera();
}

pub fn draw_overlay_fx(game: &Game) {
    let w = screen_width();
    let h = screen_height();

    if game.flash > 0.0 {
        draw_rectangle(
            0.0,
            0.0,
            w,
            h,
            Color::new(
                game.flash_color.r,
                game.flash_color.g,
                game.flash_color.b,
                game.flash * 0.38,
            ),
        );
    }

    let edge = 70.0;
    let shade = Color::new(0.0, 0.0, 0.02, 0.30);
    draw_rectangle(0.0, 0.0, w, edge, shade);
    draw_rectangle(0.0, h - edge, w, edge, shade);
    draw_rectangle(0.0, 0.0, edge, h, shade);
    draw_rectangle(w - edge, 0.0, edge, h, shade);

    let hp_fraction = (game.player.hp / game.player.max_hp).clamp(0.0, 1.0);
    if hp_fraction < 0.35 && game.mode != crate::game::Mode::Menu {
        let pulse = 0.10 + 0.10 * (game.time * 4.0).sin().abs();
        let red = Color::new(1.0, 0.12, 0.18, pulse * (1.0 - hp_fraction / 0.35));
        draw_rectangle(0.0, 0.0, w, 34.0, red);
        draw_rectangle(0.0, h - 34.0, w, 34.0, red);
        draw_rectangle(0.0, 0.0, 34.0, h, red);
        draw_rectangle(w - 34.0, 0.0, 34.0, h, red);
    }

    if game.player.dash_time > 0.0 {
        let center = vec2(w * 0.5, h * 0.5);
        let direction = game.player.vel.normalize_or_zero();
        let perpendicular = vec2(-direction.y, direction.x);
        for i in 0..18 {
            let seed = i as f32 * 12.9898;
            let offset = (seed.sin() * 43_758.547).fract();
            let along = 80.0 + offset * w * 0.7;
            let side = (offset - 0.5) * h * 1.1;
            let start = center + direction * along + perpendicular * side;
            let end = start - direction * (50.0 + offset * 90.0);
            draw_line(start.x, start.y, end.x, end.y, 1.2, alpha(game.player.accent(), 0.35));
        }
    }
}

fn draw_player(game: &Game) {
    let player = &game.player;
    let pos = player.pos;
    let radius = player.radius;
    let accent = player.accent();
    let time = game.time;

    // Ground aura / path tint.
    draw_circle(pos.x, pos.y, radius * 2.4, alpha(accent, 0.045));
    draw_circle(pos.x, pos.y, radius * 1.5, alpha(accent, 0.08));

    match player.stage {
        Stage::Asteroid => draw_asteroid(pos, radius, player, time, accent),
        Stage::Moon => draw_moon(pos, radius, player, time, accent),
        Stage::Planet => draw_planet_body(pos, radius, player, time, accent),
        Stage::Star => draw_star(pos, radius, player, time, accent),
        Stage::Giant => draw_giant(pos, radius, player, time, accent),
        Stage::BlackHole => draw_black_hole_player(pos, radius, player, time, accent),
    }

    if player.invuln > 0.0 || player.hit_flash > 0.0 {
        let flash = if player.hit_flash > 0.0 { 0.65 } else { 0.28 };
        draw_circle_lines(pos.x, pos.y, radius + 7.0, 2.2, alpha(Color::new(1.0, 0.8, 0.8, 1.0), flash));
    }

    // Facing marker: a tiny drift spark.
    let facing = vec2(player.facing.cos(), player.facing.sin());
    let tip = pos + facing * (radius + 16.0 + (time * 5.0).sin() * 2.0);
    draw_circle(tip.x, tip.y, 2.4, alpha(accent, 0.85));
    draw_line(pos.x, pos.y, tip.x, tip.y, 1.0, alpha(accent, 0.25));
}

fn draw_asteroid(pos: Vec2, radius: f32, player: &Player, time: f32, accent: Color) {
    let rotation = time * 0.55 + player.facing * 0.2;
    let sides = 9;
    let mut previous = rock_point(pos, radius, rotation, 0, 1.0);
    for i in 1..=sides {
        let next = rock_point(pos, radius, rotation, i, 1.0);
        draw_triangle(pos, previous, next, Color::new(0.34, 0.36, 0.46, 1.0));
        previous = next;
    }
    let mut previous = rock_point(pos, radius, rotation, 0, 0.78);
    for i in 1..=sides {
        let next = rock_point(pos, radius, rotation, i, 0.78);
        draw_triangle(pos - vec2(radius * 0.18, radius * 0.22), previous, next, Color::new(0.48, 0.50, 0.62, 1.0));
        previous = next;
    }
    for i in 0..3 {
        let angle = rotation + i as f32 * 2.1 + 0.7;
        let distance = radius * (0.18 + i as f32 * 0.17);
        let crater = pos + vec2(angle.cos(), angle.sin()) * distance;
        draw_circle(crater.x, crater.y, radius * (0.12 + i as f32 * 0.03), Color::new(0.20, 0.22, 0.30, 0.75));
    }
    draw_circle_lines(pos.x, pos.y, radius + 1.0, 1.4, alpha(accent, 0.40));
}

fn rock_point(pos: Vec2, radius: f32, rotation: f32, index: usize, scale: f32) -> Vec2 {
    let angle = rotation + index as f32 / 9.0 * TAU;
    let irregular = 0.82 + 0.18 * ((index as f32 * 2.31 + 1.2).sin() * 0.5 + 0.5);
    let point = pos + vec2(angle.cos(), angle.sin()) * radius * irregular * scale;
    let wobble = vec2((angle * 3.0 + 1.1).cos(), (angle * 2.0 + 0.4).sin()) * radius * 0.06;
    point + wobble
}

fn draw_moon(pos: Vec2, radius: f32, _player: &Player, time: f32, accent: Color) {
    let light = vec2(-0.35, -0.45);
    draw_circle(pos.x, pos.y, radius, Color::new(0.42, 0.45, 0.56, 1.0));
    for i in 1..=10 {
        let t = i as f32 / 10.0;
        draw_circle(
            pos.x - light.x * (1.0 - t) * radius * 0.4,
            pos.y - light.y * (1.0 - t) * radius * 0.4,
            radius * t,
            mix_color(Color::new(0.42, 0.45, 0.56, 1.0), Color::new(0.82, 0.87, 0.98, 1.0), t),
        );
    }
    for i in 0..4 {
        let angle = i as f32 * 1.7 + 0.5;
        let crater = pos + vec2(angle.cos(), angle.sin()) * radius * (0.18 + i as f32 * 0.12);
        draw_circle(crater.x, crater.y, radius * (0.10 + i as f32 * 0.025), Color::new(0.30, 0.34, 0.46, 0.65));
    }
    draw_circle_lines(pos.x, pos.y, radius + 3.0, 1.6, alpha(accent, 0.35 + 0.08 * (time * 2.0).sin()));
}

fn draw_planet_body(pos: Vec2, radius: f32, _player: &Player, time: f32, accent: Color) {
    let light = vec2(-0.4, -0.5);
    draw_circle(pos.x, pos.y, radius * 1.12, alpha(accent, 0.10));
    draw_circle(pos.x, pos.y, radius, Color::new(0.04, 0.16, 0.28, 1.0));
    for i in 1..=14 {
        let t = i as f32 / 14.0;
        draw_circle(
            pos.x - light.x * (1.0 - t) * radius * 0.45,
            pos.y - light.y * (1.0 - t) * radius * 0.45,
            radius * t,
            mix_color(Color::new(0.04, 0.16, 0.28, 1.0), Color::new(0.30, 0.82, 0.90, 1.0), t),
        );
    }
    // Continents.
    for i in 0..5 {
        let angle = i as f32 * 1.9 + time * 0.05;
        let center = pos + vec2(angle.cos(), angle.sin()) * radius * (0.22 + (i % 3) as f32 * 0.15);
        draw_circle(center.x, center.y, radius * (0.16 + (i % 2) as f32 * 0.06), alpha(Color::new(0.20, 0.92, 0.58, 1.0), 0.75));
    }
    // Cloud bands.
    for i in 0..3 {
        let offset = (i as f32 - 1.0) * radius * 0.28;
        draw_line(
            pos.x - radius * 0.65,
            pos.y + offset,
            pos.x + radius * 0.65,
            pos.y + offset - radius * 0.08,
            2.0,
            alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.18),
        );
    }
    ellipse_ring(pos, radius * 1.6, radius * 1.6, 1.2, alpha(accent, 0.35));
    draw_circle_lines(pos.x, pos.y, radius + 3.0, 2.0, alpha(accent, 0.45));
}

fn draw_star(pos: Vec2, radius: f32, _player: &Player, time: f32, accent: Color) {
    let pulse = 0.92 + 0.08 * (time * 4.0).sin();
    for i in (1..=8).rev() {
        let t = i as f32 / 8.0;
        draw_circle(
            pos.x,
            pos.y,
            radius * (0.7 + t * 1.8) * pulse,
            Color::new(1.0, 0.62, 0.24, 0.035 + 0.015 * (1.0 - t)),
        );
    }
    draw_circle(pos.x, pos.y, radius * 1.05, Color::new(1.0, 0.72, 0.30, 0.9));
    draw_circle(pos.x, pos.y, radius * 0.78, Color::new(1.0, 0.90, 0.55, 1.0));
    draw_circle(pos.x, pos.y, radius * 0.48, Color::new(1.0, 0.99, 0.92, 1.0));
    let rays = 12;
    for i in 0..rays {
        let angle = i as f32 * TAU / rays as f32 + time * 0.15;
        let length = radius * (1.5 + 0.35 * (time * 3.0 + i as f32).sin());
        let dir = vec2(angle.cos(), angle.sin());
        let start = pos + dir * radius * 1.0;
        let end = pos + dir * length;
        draw_line(start.x, start.y, end.x, end.y, 1.4, Color::new(1.0, 0.78, 0.36, 0.35));
    }
    draw_circle_lines(pos.x, pos.y, radius + 6.0, 1.6, alpha(accent, 0.35));
}

fn draw_giant(pos: Vec2, radius: f32, _player: &Player, time: f32, accent: Color) {
    let pulse = 0.94 + 0.06 * (time * 2.2).sin();
    draw_circle(pos.x, pos.y, radius * 1.7 * pulse, Color::new(1.0, 0.38, 0.18, 0.07));
    draw_circle(pos.x, pos.y, radius * 1.25 * pulse, Color::new(1.0, 0.40, 0.18, 0.12));
    draw_circle(pos.x, pos.y, radius, Color::new(0.52, 0.10, 0.10, 1.0));
    for i in 1..=12 {
        let t = i as f32 / 12.0;
        draw_circle(
            pos.x - radius * 0.22 * (1.0 - t),
            pos.y - radius * 0.28 * (1.0 - t),
            radius * t,
            mix_color(Color::new(0.52, 0.10, 0.10, 1.0), Color::new(1.0, 0.66, 0.30, 1.0), t),
        );
    }
    for i in 0..4 {
        let offset = (i as f32 - 1.5) * radius * 0.28;
        draw_line(
            pos.x - radius * 0.8,
            pos.y + offset,
            pos.x + radius * 0.8,
            pos.y + offset + radius * 0.06,
            2.4,
            Color::new(1.0, 0.55, 0.22, 0.25),
        );
    }
    draw_circle_lines(pos.x, pos.y, radius + 4.0, 2.2, alpha(accent, 0.45));
}

fn draw_black_hole_player(pos: Vec2, radius: f32, _player: &Player, time: f32, accent: Color) {
    let spin = time * 1.2;
    for i in 0..3 {
        let rx = radius * (2.0 + i as f32 * 0.35);
        let ry = radius * (0.55 + i as f32 * 0.10);
        let color = if i == 0 {
            Color::new(1.0, 0.68, 0.30, 0.55)
        } else if i == 1 {
            Color::new(0.82, 0.40, 1.0, 0.40)
        } else {
            Color::new(0.45, 0.62, 1.0, 0.28)
        };
        ellipse_ring_rotated(pos, rx, ry, 2.0, color, spin + i as f32 * 0.7);
    }
    draw_circle(pos.x, pos.y, radius * 1.25, Color::new(0.72, 0.36, 1.0, 0.10));
    draw_circle(pos.x, pos.y, radius * 1.05, Color::new(0.04, 0.01, 0.08, 1.0));
    draw_circle(pos.x, pos.y, radius, Color::new(0.0, 0.0, 0.0, 1.0));
    draw_circle_lines(pos.x, pos.y, radius * 1.18, 1.4, Color::new(0.95, 0.88, 1.0, 0.55));
    draw_circle_lines(pos.x, pos.y, radius * 1.42, 1.0, alpha(accent, 0.25));
}

fn draw_enemies(game: &Game) {
    for enemy in &game.enemies {
        if enemy.dead || !game.visible(enemy.pos, enemy.radius + 30.0) {
            continue;
        }
        let pos = enemy.pos;
        let radius = enemy.radius;
        let flash = enemy.hit_flash > 0.0;
        match enemy.kind {
            EnemyKind::Drifter => {
                glow(pos, radius * 1.5, Color::new(0.62, 0.32, 1.0, 1.0), 3);
                let color = if flash { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.56, 0.28, 0.86, 1.0) };
                fill_poly(pos, radius, 5, game.time * 0.8 + enemy.seed, color);
                fill_poly(pos, radius * 0.55, 5, -game.time * 1.1 + enemy.seed, Color::new(0.86, 0.64, 1.0, 0.75));
                outline_poly(pos, radius, 5, game.time * 0.8 + enemy.seed, Color::new(0.90, 0.72, 1.0, 0.65));
            }
            EnemyKind::Swarm => {
                let dir = enemy.vel.normalize_or_zero();
                let angle = dir.y.atan2(dir.x);
                let color = if flash { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(1.0, 0.42, 0.40, 1.0) };
                fill_poly(pos, radius, 3, angle, color);
                draw_circle(pos.x, pos.y, radius * 0.28, Color::new(1.0, 0.85, 0.75, 0.8));
            }
            EnemyKind::Shooter => {
                glow(pos, radius * 1.5, Color::new(1.0, 0.62, 0.24, 1.0), 3);
                let color = if flash { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.82, 0.48, 0.14, 1.0) };
                fill_poly(pos, radius, 4, game.time * 0.7 + enemy.seed, color);
                fill_poly(pos, radius * 0.5, 4, game.time * 0.7 + enemy.seed, Color::new(1.0, 0.82, 0.42, 1.0));
                draw_circle(pos.x, pos.y, radius * 0.22, Color::new(0.2, 0.08, 0.02, 0.9));
            }
            EnemyKind::Brute => {
                glow(pos, radius * 1.45, Color::new(1.0, 0.25, 0.32, 1.0), 3);
                let color = if flash { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.48, 0.10, 0.16, 1.0) };
                fill_poly(pos, radius, 6, game.time * 0.35 + enemy.seed, color);
                fill_poly(pos, radius * 0.68, 6, game.time * 0.35 + enemy.seed, Color::new(0.78, 0.22, 0.28, 1.0));
                outline_poly(pos, radius, 6, game.time * 0.35 + enemy.seed, Color::new(1.0, 0.55, 0.45, 0.6));
                draw_circle(pos.x, pos.y, radius * 0.2, Color::new(1.0, 0.75, 0.55, 0.9));
            }
            EnemyKind::Splitter => {
                glow(pos, radius * 1.5, Color::new(0.36, 0.92, 0.52, 1.0), 3);
                let pulse = 1.0 + (game.time * 3.0 + enemy.seed).sin() * 0.08;
                let color = if flash { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.20, 0.62, 0.36, 1.0) };
                draw_circle(pos.x, pos.y, radius * pulse, color);
                for i in 0..3 {
                    let angle = i as f32 * TAU / 3.0 + game.time * 0.9;
                    let lobe = pos + vec2(angle.cos(), angle.sin()) * radius * 0.55;
                    draw_circle(lobe.x, lobe.y, radius * 0.34, Color::new(0.44, 0.94, 0.58, 0.75));
                }
                draw_circle(pos.x, pos.y, radius * 0.18, Color::new(0.92, 1.0, 0.82, 0.9));
            }
            EnemyKind::Boss => {
                glow(pos, radius * 2.0, Color::new(1.0, 0.28, 0.55, 1.0), 5);
                for i in 0..10 {
                    let angle = game.time * 0.35 + i as f32 * TAU / 10.0;
                    let outer = pos + vec2(angle.cos(), angle.sin()) * radius * 1.55;
                    draw_line(pos.x, pos.y, outer.x, outer.y, 3.0, Color::new(1.0, 0.30, 0.52, 0.28));
                }
                let color = if flash { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.22, 0.04, 0.16, 1.0) };
                draw_circle(pos.x, pos.y, radius, color);
                draw_circle_lines(pos.x, pos.y, radius * 0.98, 3.0, Color::new(1.0, 0.34, 0.56, 0.8));
                draw_circle_lines(pos.x, pos.y, radius * 1.25, 1.5, Color::new(0.92, 0.48, 1.0, 0.45));
                let pulse = 0.86 + 0.14 * (game.time * 5.0).sin();
                draw_circle(pos.x, pos.y, radius * 0.42 * pulse, Color::new(1.0, 0.28, 0.48, 0.95));
                draw_circle(pos.x, pos.y, radius * 0.22, Color::new(1.0, 0.88, 0.82, 1.0));
            }
        }

        if enemy.slow > 0.0 {
            draw_circle(pos.x, pos.y, radius * 1.05, Color::new(0.42, 0.82, 1.0, 0.13));
        }
        if enemy.elite {
            draw_circle_lines(pos.x, pos.y, radius + 5.0, 1.6, Color::new(1.0, 0.82, 0.36, 0.75));
        }
        let show_bar = enemy.kind == EnemyKind::Boss
            || enemy.kind == EnemyKind::Brute
            || enemy.elite;
        if show_bar && enemy.hp < enemy.max_hp {
            let width = radius * 2.2;
            let y = pos.y - radius - 11.0;
            draw_rectangle(pos.x - width * 0.5, y, width, 4.0, Color::new(0.08, 0.02, 0.08, 0.85));
            let fraction = (enemy.hp / enemy.max_hp).clamp(0.0, 1.0);
            draw_rectangle(
                pos.x - width * 0.5,
                y,
                width * fraction,
                4.0,
                if enemy.kind == EnemyKind::Boss {
                    Color::new(1.0, 0.28, 0.50, 1.0)
                } else {
                    Color::new(1.0, 0.55, 0.38, 1.0)
                },
            );
        }
    }
}

fn draw_aura(game: &Game) {
    if let Some(weapon) = game
        .player
        .weapons
        .iter()
        .find(|weapon| weapon.kind == WeaponKind::Aura)
    {
        let radius = (85.0 + 10.0 * weapon.level as f32)
            * game.player.stats.area
            * if weapon.evolved { 1.4 } else { 1.0 };
        let pulse = 0.5 + 0.5 * (game.time * 2.4).sin();
        draw_circle(game.player.pos.x, game.player.pos.y, radius, Color::new(0.34, 0.90, 1.0, 0.045));
        draw_circle_lines(game.player.pos.x, game.player.pos.y, radius, 2.0, alpha(WeaponKind::Aura.color(), 0.18 + pulse * 0.12));
        draw_circle_lines(game.player.pos.x, game.player.pos.y, radius * 0.85, 1.0, alpha(WeaponKind::Aura.color(), 0.12));
    }
}

fn draw_orbit(game: &Game) {
    let Some(weapon) = game
        .player
        .weapons
        .iter()
        .find(|weapon| weapon.kind == WeaponKind::Orbit)
    else {
        return;
    };
    let count = (1 + weapon.level / 2 + if weapon.evolved { 2 } else { 0 }) as usize;
    let radius = 62.0 + weapon.level as f32 * 7.0;
    for i in 0..count {
        let angle = game.player.orbit_angle + i as f32 * TAU / count as f32;
        let pos = game.player.pos + vec2(angle.cos(), angle.sin()) * radius;
        glow(pos, 14.0, WeaponKind::Orbit.color(), 3);
        let rotation = angle + std::f32::consts::FRAC_PI_2;
        let color = if weapon.evolved {
            Color::new(0.72, 0.92, 1.0, 1.0)
        } else {
            WeaponKind::Orbit.color()
        };
        fill_poly(pos, 9.0, 4, rotation, color);
        draw_circle(pos.x, pos.y, 3.0, Color::new(1.0, 1.0, 1.0, 0.9));
        let trail = pos - vec2(angle.cos(), angle.sin()) * 18.0;
        draw_line(trail.x, trail.y, pos.x, pos.y, 1.6, alpha(color, 0.30));
    }
}

fn draw_bullets(game: &Game) {
    for bullet in &game.bullets {
        if !game.visible(bullet.pos, 20.0) {
            continue;
        }
        match bullet.kind {
            BulletKind::Pulse => {
                draw_circle(bullet.pos.x, bullet.pos.y, bullet.radius * 2.3, alpha(bullet.color, 0.18));
                draw_circle(bullet.pos.x, bullet.pos.y, bullet.radius, bullet.color);
                draw_circle(bullet.pos.x, bullet.pos.y, bullet.radius * 0.45, Color::new(1.0, 1.0, 1.0, 0.95));
            }
            BulletKind::Missile => {
                let direction = bullet.vel.normalize_or_zero();
                let tail = bullet.pos - direction * 22.0;
                draw_line(tail.x, tail.y, bullet.pos.x, bullet.pos.y, 3.0, alpha(bullet.color, 0.35));
                let angle = direction.y.atan2(direction.x);
                let tip = bullet.pos + direction * 8.0;
                let left = bullet.pos + vec2((angle + 2.5).cos(), (angle + 2.5).sin()) * 7.0;
                let right = bullet.pos + vec2((angle - 2.5).cos(), (angle - 2.5).sin()) * 7.0;
                draw_triangle(tip, left, right, bullet.color);
                draw_circle(bullet.pos.x, bullet.pos.y, 2.5, Color::new(1.0, 0.95, 0.82, 1.0));
            }
        }
    }
}

fn draw_enemy_bullets(game: &Game) {
    for bullet in &game.enemy_bullets {
        if !game.visible(bullet.pos, 16.0) {
            continue;
        }
        draw_circle(bullet.pos.x, bullet.pos.y, bullet.radius * 2.4, alpha(bullet.color, 0.16));
        draw_circle(bullet.pos.x, bullet.pos.y, bullet.radius, bullet.color);
        draw_circle(bullet.pos.x, bullet.pos.y, bullet.radius * 0.4, Color::new(1.0, 0.96, 0.86, 0.9));
    }
}

fn draw_pickups(game: &Game) {
    for pickup in &game.pickups {
        if !game.visible(pickup.pos, 18.0) {
            continue;
        }
        if pickup.life < 5.0 && (game.time * 8.0 + pickup.seed).sin() < 0.0 {
            continue;
        }
        let pulse = 1.0 + 0.15 * (game.time * 5.0 + pickup.seed).sin();
        match pickup.kind {
            PickupKind::Xp => {
                let color = Color::new(0.44, 0.92, 1.0, 1.0);
                draw_circle(pickup.pos.x, pickup.pos.y, 8.0 * pulse, alpha(color, 0.16));
                fill_poly(pickup.pos, 4.5 * pulse, 4, game.time * 1.6 + pickup.seed, color);
                draw_line(pickup.pos.x - 5.0, pickup.pos.y, pickup.pos.x + 5.0, pickup.pos.y, 1.0, alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.5));
            }
            PickupKind::Mass => {
                let color = Color::new(1.0, 0.76, 0.36, 1.0);
                draw_circle(pickup.pos.x, pickup.pos.y, 7.5 * pulse, alpha(color, 0.18));
                draw_circle(pickup.pos.x, pickup.pos.y, 3.8 * pulse, color);
                draw_circle_lines(pickup.pos.x, pickup.pos.y, 6.0 * pulse, 1.0, alpha(color, 0.5));
            }
            PickupKind::Heal => {
                let color = Color::new(0.44, 1.0, 0.62, 1.0);
                draw_circle(pickup.pos.x, pickup.pos.y, 9.0 * pulse, alpha(color, 0.18));
                draw_circle(pickup.pos.x, pickup.pos.y, 6.0, color);
                draw_rectangle(pickup.pos.x - 1.5, pickup.pos.y - 4.0, 3.0, 8.0, Color::new(0.04, 0.20, 0.10, 0.9));
                draw_rectangle(pickup.pos.x - 4.0, pickup.pos.y - 1.5, 8.0, 3.0, Color::new(0.04, 0.20, 0.10, 0.9));
            }
        }
    }
}

fn draw_black_holes(game: &Game) {
    for hole in &game.black_holes {
        let fade = (hole.life / hole.max_life).clamp(0.0, 1.0);
        let pos = hole.pos;
        let radius = hole.radius;
        draw_circle(pos.x, pos.y, radius * 1.6, Color::new(0.68, 0.36, 1.0, 0.06 * fade));
        draw_circle(pos.x, pos.y, radius, Color::new(0.05, 0.01, 0.10, 0.85 * fade));
        draw_circle(pos.x, pos.y, radius * 0.48, Color::new(0.0, 0.0, 0.0, 0.95 * fade));
        for i in 0..3 {
            let rx = radius * (1.2 + i as f32 * 0.18);
            let ry = radius * (0.30 + i as f32 * 0.06);
            ellipse_ring_rotated(
                pos,
                rx,
                ry,
                1.6,
                Color::new(1.0, 0.58, 0.28, (0.5 - i as f32 * 0.12) * fade),
                game.time * 1.6 + i as f32 * 0.6,
            );
        }
        draw_circle_lines(pos.x, pos.y, radius * 1.05, 1.2, alpha(Color::new(0.95, 0.85, 1.0, 1.0), 0.45 * fade));
    }
}

fn draw_particles(game: &Game) {
    for particle in &game.particles {
        if !game.visible(particle.pos, particle.size + 6.0) {
            continue;
        }
        let fraction = (particle.life / particle.max_life).clamp(0.0, 1.0);
        draw_circle(
            particle.pos.x,
            particle.pos.y,
            particle.size * (0.4 + fraction * 0.6),
            alpha(particle.color, 0.15 + fraction * 0.75),
        );
    }
}

fn draw_lightnings(game: &Game) {
    for lightning in &game.lightnings {
        let fraction = (lightning.life / lightning.max_life).clamp(0.0, 1.0);
        for pair in lightning.points.windows(2) {
            draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, 6.0, alpha(lightning.color, 0.10 * fraction));
            draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, 2.0, alpha(Color::new(0.96, 0.92, 1.0, 1.0), 0.75 * fraction));
        }
        if let Some(last) = lightning.points.last() {
            draw_circle(last.x, last.y, 5.0, alpha(lightning.color, 0.6 * fraction));
        }
    }
}

fn draw_floating_texts(game: &Game) {
    for text in &game.texts {
        let fraction = (text.life / text.max_life).clamp(0.0, 1.0);
        let size = text.size * 0.9;
        let dimensions = measure_text(&text.text, None, size as u16, 1.0);
        draw_text(
            &text.text,
            text.pos.x - dimensions.width * 0.5 + 1.0,
            text.pos.y + 1.0,
            size,
            alpha(Color::new(0.0, 0.0, 0.0, 1.0), 0.5 * fraction),
        );
        draw_text(
            &text.text,
            text.pos.x - dimensions.width * 0.5,
            text.pos.y,
            size,
            alpha(text.color, fraction),
        );
    }
}

fn fill_poly(center: Vec2, radius: f32, sides: usize, rotation: f32, color: Color) {
    let mut previous = center + vec2(rotation.cos(), rotation.sin()) * radius;
    for i in 1..=sides {
        let angle = rotation + i as f32 / sides as f32 * TAU;
        let next = center + vec2(angle.cos(), angle.sin()) * radius;
        draw_triangle(center, previous, next, color);
        previous = next;
    }
}

fn outline_poly(center: Vec2, radius: f32, sides: usize, rotation: f32, color: Color) {
    let mut previous = center + vec2(rotation.cos(), rotation.sin()) * radius;
    for i in 1..=sides {
        let angle = rotation + i as f32 / sides as f32 * TAU;
        let next = center + vec2(angle.cos(), angle.sin()) * radius;
        draw_line(previous.x, previous.y, next.x, next.y, 1.4, color);
        previous = next;
    }
}

fn glow(pos: Vec2, radius: f32, color: Color, layers: usize) {
    for i in (1..=layers).rev() {
        let t = i as f32 / layers as f32;
        draw_circle(pos.x, pos.y, radius * (0.5 + t * 0.8), alpha(color, 0.055));
    }
}

fn ellipse_ring(center: Vec2, rx: f32, ry: f32, thickness: f32, color: Color) {
    ellipse_ring_rotated(center, rx, ry, thickness, color, 0.0);
}

fn ellipse_ring_rotated(center: Vec2, rx: f32, ry: f32, thickness: f32, color: Color, rotation: f32) {
    let segments = 64;
    let (sin_r, cos_r) = rotation.sin_cos();
    let mut previous = center + vec2(rx, 0.0);
    for i in 1..=segments {
        let angle = i as f32 / segments as f32 * TAU;
        let point = vec2(angle.cos() * rx, angle.sin() * ry);
        let rotated = vec2(
            point.x * cos_r - point.y * sin_r,
            point.x * sin_r + point.y * cos_r,
        );
        let next = center + rotated;
        draw_line(previous.x, previous.y, next.x, next.y, thickness, color);
        previous = next;
    }
}
