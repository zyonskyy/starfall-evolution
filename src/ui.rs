//! HUD, menus, evolution cards, and touch-friendly layout.

use macroquad::prelude::*;

use crate::background::alpha;
use crate::game::{Game, Mode, Path, Upgrade};

pub fn scale() -> f32 {
    (screen_width().min(screen_height()) / 720.0).clamp(0.72, 2.1)
}

pub fn pointer_pressed() -> Option<Vec2> {
    if is_mouse_button_pressed(MouseButton::Left) {
        let (x, y) = mouse_position();
        return Some(vec2(x, y));
    }
    for touch in touches() {
        if touch.phase == TouchPhase::Started {
            return Some(touch.position);
        }
    }
    None
}

pub fn start_rect() -> Rect {
    let s = scale();
    let w = (360.0 * s).min(screen_width() - 56.0);
    let h = 62.0 * s;
    Rect::new((screen_width() - w) * 0.5, screen_height() * 0.63, w, h)
}

pub fn pause_rect() -> Rect {
    let s = scale();
    Rect::new(screen_width() - 58.0 * s, 14.0 * s, 44.0 * s, 44.0 * s)
}

pub fn dash_rect() -> Rect {
    let s = scale();
    Rect::new(screen_width() - 126.0 * s, screen_height() - 92.0 * s, 104.0 * s, 62.0 * s)
}

pub fn two_button_rects() -> (Rect, Rect) {
    let s = scale();
    let w = (230.0 * s).min((screen_width() - 70.0) * 0.5);
    let h = 56.0 * s;
    let gap = 18.0 * s;
    let total = w * 2.0 + gap;
    let x = (screen_width() - total) * 0.5;
    let y = screen_height() * 0.70;
    (
        Rect::new(x, y, w, h),
        Rect::new(x + w + gap, y, w, h),
    )
}

pub fn choice_rects(count: usize) -> Vec<Rect> {
    let s = scale();
    let count = count.max(1);
    if screen_width() >= 820.0 {
        let gap = 18.0 * s;
        let card_w = ((screen_width() - gap * (count as f32 + 1.0)) / count as f32)
            .min(350.0 * s);
        let card_h = (screen_height() * 0.58).min(310.0 * s);
        let total = card_w * count as f32 + gap * (count as f32 - 1.0);
        let start_x = (screen_width() - total) * 0.5;
        let y = (screen_height() - card_h) * 0.5 + 22.0 * s;
        (0..count)
            .map(|i| Rect::new(start_x + i as f32 * (card_w + gap), y, card_w, card_h))
            .collect()
    } else {
        let gap = 12.0 * s;
        let card_w = (screen_width() - 40.0).min(560.0);
        let card_h = ((screen_height() * 0.66 - gap * 2.0) / count as f32).min(152.0 * s);
        let total = card_h * count as f32 + gap * (count as f32 - 1.0);
        let x = (screen_width() - card_w) * 0.5;
        let y = (screen_height() - total) * 0.5 + 20.0 * s;
        (0..count)
            .map(|i| Rect::new(x, y + i as f32 * (card_h + gap), card_w, card_h))
            .collect()
    }
}

pub fn choice_index(pos: Vec2, count: usize) -> Option<usize> {
    choice_rects(count)
        .into_iter()
        .position(|rect| rect.contains(pos))
}

pub fn draw(game: &Game) {
    let s = scale();
    if game.mode != Mode::Menu {
        draw_hud(game, s);
    }
    match game.mode {
        Mode::Menu => draw_menu(game, s),
        Mode::Playing => {}
        Mode::LevelUp => draw_levelup(game, s),
        Mode::PathChoice => draw_path_choice(game, s),
        Mode::Paused => draw_paused(game, s),
        Mode::GameOver => draw_gameover(game, s),
        Mode::Victory => draw_victory(game, s),
    }
    draw_banner(game, s);
}

fn draw_hud(game: &Game, s: f32) {
    let pad = 16.0 * s;
    let bar_w = (275.0 * s).min(screen_width() * 0.44);

    // Hull.
    text("HULL", pad, pad + 11.0 * s, 12.0 * s, Color::new(0.72, 0.80, 0.94, 0.9));
    let hp_fraction = (game.player.hp / game.player.max_hp).clamp(0.0, 1.0);
    bar(
        pad,
        pad + 16.0 * s,
        bar_w,
        17.0 * s,
        hp_fraction,
        if hp_fraction < 0.3 {
            Color::new(1.0, 0.28, 0.32, 1.0)
        } else {
            Color::new(0.42, 0.94, 0.66, 1.0)
        },
    );
    text(
        &format!("{:.0} / {:.0}", game.player.hp.ceil(), game.player.max_hp),
        pad + 8.0 * s,
        pad + 29.0 * s,
        12.0 * s,
        Color::new(0.88, 0.94, 1.0, 0.95),
    );

    // XP.
    bar(
        pad,
        pad + 38.0 * s,
        bar_w * 0.78,
        8.0 * s,
        game.player.xp_fraction(),
        Color::new(0.46, 0.82, 1.0, 1.0),
    );
    text(
        &format!("LV {}", game.player.level),
        pad,
        pad + 60.0 * s,
        14.0 * s,
        Color::new(0.72, 0.90, 1.0, 0.95),
    );

    // Mass / stage progress.
    let next_stage = game
        .player
        .stage
        .next()
        .map(|stage| stage.name())
        .unwrap_or("MAX");
    text(
        &format!(
            "{}  |  MASS {:.0}  ->  {}",
            game.player.stage.name().to_uppercase(),
            game.player.mass,
            next_stage.to_uppercase()
        ),
        pad,
        pad + 80.0 * s,
        11.0 * s,
        alpha(game.player.stage.color(), 0.95),
    );
    bar(
        pad,
        pad + 86.0 * s,
        bar_w,
        7.0 * s,
        game.player.stage_fraction(),
        game.player.stage.color(),
    );

    // Timer.
    let timer = format_time(game.run_time);
    let timer_size = 34.0 * s;
    let dimensions = measure_text(&timer, None, timer_size as u16, 1.0);
    draw_text(
        &timer,
        (screen_width() - dimensions.width) * 0.5,
        pad + 32.0 * s,
        timer_size,
        Color::new(0.94, 0.97, 1.0, 0.96),
    );
    let sub = format!("{} KILLS  |  {} ESSENCE", game.kills, game.essence);
    let sub_dimensions = measure_text(&sub, None, (11.0 * s) as u16, 1.0);
    draw_text(
        &sub,
        (screen_width() - sub_dimensions.width) * 0.5,
        pad + 49.0 * s,
        11.0 * s,
        Color::new(0.68, 0.78, 0.94, 0.75),
    );

    // Path badge.
    if let Some(path) = game.player.path {
        let label = if game.player.path_mastery {
            format!("{} MASTER", path.name())
        } else {
            path.name().to_owned()
        };
        let width = 92.0 * s;
        let height = 24.0 * s;
        let x = screen_width() - width - 16.0 * s;
        let y = pad + 52.0 * s;
        rounded_rect(Rect::new(x, y, width, height), 0.4, 8, alpha(path.color(), 0.18));
        rounded_rect_lines(Rect::new(x, y, width, height), 0.4, 8, 1.2, alpha(path.color(), 0.7));
        let dimensions = measure_text(&label, None, (12.0 * s) as u16, 1.0);
        draw_text(
            &label,
            x + (width - dimensions.width) * 0.5,
            y + height * 0.68,
            12.0 * s,
            path.color(),
        );
    }

    // Weapons.
    let chip_h = 27.0 * s;
    let chip_w = (218.0 * s).min(screen_width() * 0.55);
    let mut y = screen_height() - pad - chip_h;
    for weapon in game.player.weapons.iter().rev() {
        let color = if weapon.evolved {
            Color::new(1.0, 0.84, 0.42, 1.0)
        } else {
            weapon.kind.color()
        };
        rounded_rect(
            Rect::new(pad, y, chip_w, chip_h),
            0.35,
            8,
            Color::new(0.03, 0.04, 0.10, 0.72),
        );
        rounded_rect_lines(
            Rect::new(pad, y, chip_w, chip_h),
            0.35,
            8,
            1.0,
            alpha(color, 0.45),
        );
        draw_circle(pad + 12.0 * s, y + chip_h * 0.5, 4.5 * s, color);
        text(
            weapon.display_name(),
            pad + 23.0 * s,
            y + chip_h * 0.66,
            11.5 * s,
            Color::new(0.86, 0.92, 1.0, 0.95),
        );
        for level in 0..weapon.kind.max_level() {
            let px = pad + chip_w - 10.0 * s - level as f32 * 7.0 * s;
            let filled = level < weapon.level;
            draw_rectangle(
                px,
                y + chip_h * 0.5 - 2.5 * s,
                4.0 * s,
                5.0 * s,
                if filled { color } else { Color::new(0.24, 0.28, 0.40, 0.7) },
            );
        }
        y -= chip_h + 5.0 * s;
    }

    // Dash button (touch-friendly, also clickable with mouse).
    let dash = dash_rect();
    let ready = game.player.dash_cd <= 0.0;
    rounded_rect(dash, 0.28, 10, Color::new(0.03, 0.05, 0.12, 0.82));
    rounded_rect_lines(
        dash,
        0.28,
        10,
        2.0,
        if ready {
            alpha(game.player.accent(), 0.9)
        } else {
            Color::new(0.30, 0.36, 0.50, 0.55)
        },
    );
    if !ready {
        let fraction = 1.0 - (game.player.dash_cd / 2.4).clamp(0.0, 1.0);
        let fill = Rect::new(dash.x + 2.0, dash.y + 2.0, (dash.w - 4.0) * fraction, dash.h - 4.0);
        rounded_rect(fill, 0.25, 8, alpha(game.player.accent(), 0.18));
    }
    let label = if ready { "DASH" } else { "CHARGE" };
    let dimensions = measure_text(label, None, (15.0 * s) as u16, 1.0);
    draw_text(
        label,
        dash.x + (dash.w - dimensions.width) * 0.5,
        dash.y + dash.h * 0.58,
        15.0 * s,
        if ready {
            Color::new(0.92, 0.98, 1.0, 1.0)
        } else {
            Color::new(0.58, 0.64, 0.78, 0.8)
        },
    );
    let hint = if cfg!(target_os = "android") { "TAP" } else { "SPACE" };
    let hint_dimensions = measure_text(hint, None, (8.5 * s) as u16, 1.0);
    draw_text(
        hint,
        dash.x + (dash.w - hint_dimensions.width) * 0.5,
        dash.y + dash.h * 0.82,
        8.5 * s,
        Color::new(0.58, 0.68, 0.84, 0.6),
    );

    // Pause button.
    let pause = pause_rect();
    rounded_rect(pause, 0.35, 8, Color::new(0.03, 0.05, 0.12, 0.7));
    rounded_rect_lines(pause, 0.35, 8, 1.0, Color::new(0.50, 0.62, 0.85, 0.45));
    let cx = pause.x + pause.w * 0.5;
    let cy = pause.y + pause.h * 0.5;
    draw_rectangle(cx - 7.0 * s, cy - 8.0 * s, 4.5 * s, 16.0 * s, Color::new(0.85, 0.92, 1.0, 0.9));
    draw_rectangle(cx + 2.5 * s, cy - 8.0 * s, 4.5 * s, 16.0 * s, Color::new(0.85, 0.92, 1.0, 0.9));
}

fn draw_menu(game: &Game, s: f32) {
    let center_x = screen_width() * 0.5;

    // Hero planet.
    let planet_pos = if screen_width() > 900.0 {
        vec2(screen_width() * 0.80, screen_height() * 0.34)
    } else {
        vec2(screen_width() * 0.72, screen_height() * 0.23)
    };
    let planet_radius = (88.0 * s).min(screen_height() * 0.14);
    draw_menu_planet(planet_pos, planet_radius, game.time);

    let title = "STARFALL";
    let title_size = (86.0 * s).min(screen_width() * 0.17);
    let dimensions = measure_text(title, None, title_size as u16, 1.0);
    let title_x = center_x - dimensions.width * 0.5;
    let title_y = screen_height() * 0.30;
    for i in 1..=4 {
        draw_text(
            title,
            title_x + i as f32 * 1.2,
            title_y + i as f32 * 1.2,
            title_size,
            Color::new(0.52, 0.34, 1.0, 0.10),
        );
    }
    draw_text(title, title_x, title_y, title_size, Color::new(0.94, 0.97, 1.0, 1.0));

    let subtitle = "E V O L U T I O N";
    let subtitle_size = 24.0 * s;
    let subtitle_dimensions = measure_text(subtitle, None, subtitle_size as u16, 1.0);
    draw_text(
        subtitle,
        center_x - subtitle_dimensions.width * 0.5,
        title_y + 32.0 * s,
        subtitle_size,
        Color::new(0.62, 0.82, 1.0, 0.9),
    );

    let tagline = "Dari debu bintang menjadi lubang hitam.";
    let tagline_size = 15.0 * s;
    let tagline_dimensions = measure_text(tagline, None, tagline_size as u16, 1.0);
    draw_text(
        tagline,
        center_x - tagline_dimensions.width * 0.5,
        title_y + 66.0 * s,
        tagline_size,
        Color::new(0.74, 0.80, 0.95, 0.75),
    );

    let start = start_rect();
    let hovered = start.contains(vec2(mouse_position().0, mouse_position().1));
    rounded_rect(
        start,
        0.35,
        12,
        if hovered {
            Color::new(0.20, 0.42, 0.88, 0.95)
        } else {
            Color::new(0.10, 0.24, 0.62, 0.92)
        },
    );
    rounded_rect_lines(
        start,
        0.35,
        12,
        2.0,
        Color::new(0.52, 0.86, 1.0, 0.85),
    );
    let start_label = "MULAI PERJALANAN";
    let start_size = 20.0 * s;
    let start_dimensions = measure_text(start_label, None, start_size as u16, 1.0);
    draw_text(
        start_label,
        start.x + (start.w - start_dimensions.width) * 0.5,
        start.y + start.h * 0.62,
        start_size,
        Color::new(0.94, 0.98, 1.0, 1.0),
    );

    let hint = "ENTER / TAP";
    let hint_size = 10.0 * s;
    let hint_dimensions = measure_text(hint, None, hint_size as u16, 1.0);
    draw_text(
        hint,
        start.x + (start.w - hint_dimensions.width) * 0.5,
        start.y + start.h + 18.0 * s,
        hint_size,
        Color::new(0.62, 0.72, 0.90, 0.6),
    );

    let controls = if cfg!(target_os = "android") {
        "GESER = bergerak   TAP DASH = dash   serangan otomatis"
    } else {
        "WASD = bergerak   SPACE = dash   ESC = pause   serangan otomatis"
    };
    let controls_size = 12.0 * s;
    let controls_dimensions = measure_text(controls, None, controls_size as u16, 1.0);
    draw_text(
        controls,
        center_x - controls_dimensions.width * 0.5,
        screen_height() * 0.84,
        controls_size,
        Color::new(0.68, 0.76, 0.92, 0.7),
    );

    let best = format!(
        "REKOR SESI  {}  |  {} KILLS",
        format_time(game.best_time),
        game.best_kills
    );
    let best_size = 11.0 * s;
    let best_dimensions = measure_text(&best, None, best_size as u16, 1.0);
    draw_text(
        &best,
        center_x - best_dimensions.width * 0.5,
        screen_height() * 0.89,
        best_size,
        Color::new(0.58, 0.66, 0.84, 0.55),
    );

    let version = "v0.1  -  Rust + macroquad  -  no assets";
    let version_size = 9.0 * s;
    let version_dimensions = measure_text(version, None, version_size as u16, 1.0);
    draw_text(
        version,
        center_x - version_dimensions.width * 0.5,
        screen_height() - 14.0 * s,
        version_size,
        Color::new(0.42, 0.48, 0.64, 0.5),
    );
}

fn draw_levelup(game: &Game, s: f32) {
    dim(0.66);
    let title = "EVOLUSI TERSEDIA";
    let title_size = (34.0 * s).min(screen_width() * 0.07);
    center_text(title, screen_height() * 0.12, title_size, Color::new(0.92, 0.96, 1.0, 1.0));
    let subtitle = format!("LEVEL {}  -  PILIH SATU MUTASI", game.player.level);
    center_text(
        &subtitle,
        screen_height() * 0.12 + 26.0 * s,
        13.0 * s,
        Color::new(0.62, 0.78, 1.0, 0.85),
    );

    let rects = choice_rects(game.choices.len());
    for (index, (rect, upgrade)) in rects.iter().zip(game.choices.iter()).enumerate() {
        let hovered = rect.contains(vec2(mouse_position().0, mouse_position().1));
        draw_upgrade_card(*rect, upgrade, index, s, hovered);
    }

    center_text(
        "KLIK KARTU ATAU TEKAN 1 / 2 / 3",
        screen_height() - 22.0 * s,
        10.0 * s,
        Color::new(0.60, 0.68, 0.86, 0.6),
    );
}

fn draw_upgrade_card(rect: Rect, upgrade: &Upgrade, index: usize, s: f32, hovered: bool) {
    rounded_rect(rect, 0.06, 10, Color::new(0.02, 0.03, 0.09, 0.96));
    rounded_rect_lines(
        rect,
        0.06,
        10,
        if hovered { 3.0 } else { 1.6 },
        alpha(upgrade.color, if hovered { 1.0 } else { 0.6 }),
    );
    let inner = Rect::new(rect.x + 3.0, rect.y + 3.0, rect.w - 6.0, rect.h - 6.0);
    rounded_rect_lines(inner, 0.05, 10, 0.8, alpha(upgrade.color, 0.18));

    let key_center = vec2(rect.x + 24.0 * s, rect.y + 24.0 * s);
    draw_circle(key_center.x, key_center.y, 12.0 * s, alpha(upgrade.color, 0.18));
    draw_circle_lines(key_center.x, key_center.y, 12.0 * s, 1.2, alpha(upgrade.color, 0.65));
    let key = format!("{}", index + 1);
    let key_dimensions = measure_text(&key, None, (13.0 * s) as u16, 1.0);
    draw_text(
        &key,
        key_center.x - key_dimensions.width * 0.5,
        key_center.y + 5.0 * s,
        13.0 * s,
        alpha(upgrade.color, 0.95),
    );

    draw_text(
        upgrade.tag,
        rect.x + 44.0 * s,
        rect.y + 22.0 * s,
        9.0 * s,
        alpha(upgrade.color, 0.85),
    );
    text(
        &upgrade.title,
        rect.x + 18.0 * s,
        rect.y + 52.0 * s,
        (19.0 * s).min(rect.w * 0.08 + 11.0),
        Color::new(0.94, 0.97, 1.0, 1.0),
    );

    let desc_size = 11.5 * s;
    draw_wrapped(
        &upgrade.description,
        rect.x + 18.0 * s,
        rect.y + 74.0 * s,
        rect.w - 36.0 * s,
        desc_size,
        Color::new(0.72, 0.80, 0.94, 0.85),
        5,
    );

    let footer = format!("{}  /  {}", upgrade.tag, if hovered { "PILIH" } else { "KLIK" });
    draw_text(
        &footer,
        rect.x + 18.0 * s,
        rect.y + rect.h - 14.0 * s,
        9.0 * s,
        alpha(upgrade.color, 0.55),
    );
}

fn draw_path_choice(game: &Game, s: f32) {
    dim(0.70);
    let title = "PILIH JALUR EVOLUSI";
    let title_size = (32.0 * s).min(screen_width() * 0.068);
    center_text(title, screen_height() * 0.12, title_size, Color::new(0.94, 0.97, 1.0, 1.0));
    center_text(
        "Keputusan ini membentuk seluruh perjalananmu.",
        screen_height() * 0.12 + 26.0 * s,
        12.5 * s,
        Color::new(0.66, 0.80, 1.0, 0.8),
    );

    let rects = choice_rects(Path::ALL.len());
    for (index, (rect, path)) in rects.iter().zip(Path::ALL.iter()).enumerate() {
        let hovered = rect.contains(vec2(mouse_position().0, mouse_position().1));
        draw_path_card(*rect, *path, index, s, hovered);
    }
    let _ = game;
}

fn draw_path_card(rect: Rect, path: Path, index: usize, s: f32, hovered: bool) {
    rounded_rect(rect, 0.06, 10, Color::new(0.02, 0.03, 0.09, 0.96));
    rounded_rect_lines(
        rect,
        0.06,
        10,
        if hovered { 3.0 } else { 1.6 },
        alpha(path.color(), if hovered { 1.0 } else { 0.65 }),
    );
    draw_circle(rect.x + 34.0 * s, rect.y + 34.0 * s, 20.0 * s, alpha(path.color(), 0.12));
    draw_path_icon(rect.x + 34.0 * s, rect.y + 34.0 * s, 13.0 * s, path);

    draw_text(
        format!("{}", index + 1),
        rect.x + rect.w - 26.0 * s,
        rect.y + 24.0 * s,
        12.0 * s,
        alpha(path.color(), 0.7),
    );
    text(
        path.name(),
        rect.x + 66.0 * s,
        rect.y + 32.0 * s,
        21.0 * s,
        path.color(),
    );
    text(
        path.subtitle(),
        rect.x + 66.0 * s,
        rect.y + 51.0 * s,
        11.0 * s,
        Color::new(0.78, 0.86, 1.0, 0.8),
    );
    draw_wrapped(
        path.description(),
        rect.x + 18.0 * s,
        rect.y + 78.0 * s,
        rect.w - 36.0 * s,
        11.5 * s,
        Color::new(0.74, 0.82, 0.95, 0.85),
        4,
    );

    let bonus = match path {
        Path::Cryo => "+4 ARMOR  /  +18% SLOW",
        Path::Bio => "+1.4 REGEN  /  +2% LIFESTEAL",
        Path::War => "+24% DAMAGE  /  +5% CRIT",
    };
    draw_text(
        bonus,
        rect.x + 18.0 * s,
        rect.y + rect.h - 16.0 * s,
        9.5 * s,
        alpha(path.color(), 0.7),
    );
}

fn draw_path_icon(x: f32, y: f32, radius: f32, path: Path) {
    match path {
        Path::Cryo => {
            for i in 0..3 {
                let angle = i as f32 * std::f32::consts::PI / 3.0;
                let dir = vec2(angle.cos(), angle.sin());
                draw_line(x - dir.x * radius, y - dir.y * radius, x + dir.x * radius, y + dir.y * radius, 1.6, path.color());
                for side in [-1.0, 1.0] {
                    let base = vec2(x, y) + dir * radius * 0.55 * side;
                    let perp = vec2(-dir.y, dir.x) * radius * 0.3;
                    draw_line(base.x, base.y, base.x + perp.x, base.y + perp.y, 1.2, path.color());
                    draw_line(base.x, base.y, base.x - perp.x, base.y - perp.y, 1.2, path.color());
                }
            }
        }
        Path::Bio => {
            draw_circle_lines(x - radius * 0.35, y, radius * 0.55, 1.5, path.color());
            draw_circle_lines(x + radius * 0.35, y, radius * 0.55, 1.5, path.color());
            draw_line(x - radius * 0.35, y - radius * 0.55, x + radius * 0.35, y + radius * 0.55, 1.2, path.color());
            draw_line(x - radius * 0.35, y + radius * 0.55, x + radius * 0.35, y - radius * 0.55, 1.2, path.color());
        }
        Path::War => {
            let top = vec2(x, y - radius);
            let left = vec2(x - radius * 0.9, y + radius * 0.7);
            let right = vec2(x + radius * 0.9, y + radius * 0.7);
            draw_triangle(top, left, right, alpha(path.color(), 0.22));
            draw_line(top.x, top.y, left.x, left.y, 1.6, path.color());
            draw_line(top.x, top.y, right.x, right.y, 1.6, path.color());
            draw_line(left.x, left.y, right.x, right.y, 1.6, path.color());
            draw_line(x, y - radius * 0.8, x, y + radius * 0.8, 1.2, path.color());
        }
    }
}

fn draw_paused(game: &Game, s: f32) {
    dim(0.66);
    center_text("PAUSE", screen_height() * 0.30, 44.0 * s, Color::new(0.94, 0.97, 1.0, 1.0));
    let stats = format!(
        "{}  |  {} KILLS  |  {}",
        format_time(game.run_time),
        game.kills,
        game.player.stage.name().to_uppercase()
    );
    center_text(&stats, screen_height() * 0.30 + 34.0 * s, 14.0 * s, Color::new(0.68, 0.80, 1.0, 0.85));

    let (left, right) = two_button_rects();
    draw_button(left, "LANJUTKAN", Color::new(0.42, 0.90, 1.0, 1.0), s);
    draw_button(right, "MENU", Color::new(1.0, 0.56, 0.62, 1.0), s);
    center_text(
        "ESC = lanjutkan",
        right.y + right.h + 26.0 * s,
        10.0 * s,
        Color::new(0.60, 0.68, 0.86, 0.55),
    );
}

fn draw_gameover(game: &Game, s: f32) {
    dim(0.72);
    center_text("HULL HANCUR", screen_height() * 0.22, (46.0 * s).min(screen_width() * 0.09), Color::new(1.0, 0.52, 0.58, 1.0));
    center_text(
        "Debu bintangmu memudar... untuk sekarang.",
        screen_height() * 0.22 + 32.0 * s,
        13.0 * s,
        Color::new(0.78, 0.82, 0.96, 0.8),
    );
    draw_run_stats(game, s, 0.32);
    let (left, right) = two_button_rects();
    draw_button(left, "MAIN LAGI", Color::new(0.46, 0.92, 1.0, 1.0), s);
    draw_button(right, "MENU", Color::new(1.0, 0.62, 0.52, 1.0), s);
}

fn draw_victory(game: &Game, s: f32) {
    dim(0.70);
    center_text("LUBANG HITAM", screen_height() * 0.19, (50.0 * s).min(screen_width() * 0.095), Color::new(0.82, 0.58, 1.0, 1.0));
    center_text(
        "TERCAPAI - kamu menjadi penguasa galaksi.",
        screen_height() * 0.19 + 34.0 * s,
        15.0 * s,
        Color::new(0.92, 0.86, 1.0, 0.9),
    );
    draw_run_stats(game, s, 0.31);
    let (left, right) = two_button_rects();
    draw_button(left, "MAIN LAGI", Color::new(0.76, 0.58, 1.0, 1.0), s);
    draw_button(right, "MENU", Color::new(0.46, 0.92, 1.0, 1.0), s);
}

fn draw_run_stats(game: &Game, s: f32, start: f32) {
    let rows = [
        ("WAKTU", format_time(game.run_time)),
        ("KILLS", format!("{}", game.kills)),
        ("LEVEL", format!("{}", game.player.level)),
        ("EVOLUSI", game.player.stage.name().to_uppercase()),
        ("MASS", format!("{:.0}", game.player.mass)),
        ("JALUR", game.player.path.map(|p| p.name().to_owned()).unwrap_or_else(|| "-".to_owned())),
    ];
    let panel_w = (420.0 * s).min(screen_width() - 50.0);
    let row_h = 26.0 * s;
    let panel_h = row_h * rows.len() as f32 + 24.0 * s;
    let x = (screen_width() - panel_w) * 0.5;
    let y = screen_height() * start;
    rounded_rect(
        Rect::new(x, y, panel_w, panel_h),
        0.05,
        10,
        Color::new(0.02, 0.03, 0.08, 0.85),
    );
    rounded_rect_lines(
        Rect::new(x, y, panel_w, panel_h),
        0.05,
        10,
        1.2,
        Color::new(0.42, 0.58, 0.92, 0.4),
    );
    for (index, (label, value)) in rows.iter().enumerate() {
        let row_y = y + 22.0 * s + index as f32 * row_h;
        draw_text(label, x + 22.0 * s, row_y, 10.5 * s, Color::new(0.52, 0.64, 0.86, 0.75));
        let dimensions = measure_text(value, None, (12.5 * s) as u16, 1.0);
        draw_text(
            value,
            x + panel_w - 22.0 * s - dimensions.width,
            row_y,
            12.5 * s,
            Color::new(0.90, 0.94, 1.0, 0.95),
        );
    }
}

fn draw_button(rect: Rect, label: &str, color: Color, s: f32) {
    let hovered = rect.contains(vec2(mouse_position().0, mouse_position().1));
    rounded_rect(
        rect,
        0.3,
        10,
        if hovered {
            alpha(color, 0.30)
        } else {
            Color::new(0.03, 0.05, 0.12, 0.85)
        },
    );
    rounded_rect_lines(rect, 0.3, 10, 1.8, alpha(color, 0.8));
    let size = 16.0 * s;
    let dimensions = measure_text(label, None, size as u16, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - dimensions.width) * 0.5,
        rect.y + rect.h * 0.62,
        size,
        Color::new(0.92, 0.97, 1.0, 0.96),
    );
}

fn draw_banner(game: &Game, s: f32) {
    let Some((message, timer)) = &game.banner else {
        return;
    };
    let fade = (*timer / 0.6).clamp(0.0, 1.0).min(1.0);
    let size = (22.0 * s).min(screen_width() * 0.045);
    let dimensions = measure_text(message, None, size as u16, 1.0);
    let x = (screen_width() - dimensions.width) * 0.5;
    let y = if game.mode == Mode::Playing {
        screen_height() * 0.19
    } else {
        screen_height() * 0.08
    };
    draw_text(message, x + 2.0, y + 2.0, size, alpha(Color::new(0.0, 0.0, 0.0, 1.0), 0.5 * fade));
    draw_text(
        message,
        x,
        y,
        size,
        alpha(Color::new(0.98, 0.92, 0.78, 1.0), 0.95 * fade),
    );
}

fn draw_menu_planet(pos: Vec2, radius: f32, time: f32) {
    let light = vec2(-0.4, -0.5);
    for i in (1..=5).rev() {
        let t = i as f32 / 5.0;
        draw_circle(pos.x, pos.y, radius * (1.0 + t * 0.5), Color::new(0.42, 0.60, 1.0, 0.025));
    }
    ellipse_ring_menu(pos, radius * 2.0, radius * 0.55, 2.0, Color::new(0.62, 0.82, 1.0, 0.20), time * 0.02);
    draw_circle(pos.x, pos.y, radius, Color::new(0.04, 0.12, 0.25, 1.0));
    for i in 1..=14 {
        let t = i as f32 / 14.0;
        draw_circle(
            pos.x - light.x * (1.0 - t) * radius * 0.5,
            pos.y - light.y * (1.0 - t) * radius * 0.5,
            radius * t,
            Color::new(
                0.04 + 0.24 * t,
                0.12 + 0.58 * t,
                0.25 + 0.55 * t,
                1.0,
            ),
        );
    }
    draw_circle(pos.x + radius * 0.30, pos.y + radius * 0.15, radius * 0.9, Color::new(0.0, 0.0, 0.03, 0.55));
    draw_circle_lines(pos.x, pos.y, radius + 2.0, 1.6, Color::new(0.42, 0.78, 1.0, 0.35));
    ellipse_ring_menu(pos, radius * 2.0, radius * 0.55, 3.0, Color::new(0.62, 0.82, 1.0, 0.32), time * 0.02);
}

fn ellipse_ring_menu(center: Vec2, rx: f32, ry: f32, thickness: f32, color: Color, rotation: f32) {
    let segments = 72;
    let (sin_r, cos_r) = rotation.sin_cos();
    let mut previous = center + vec2(rx, 0.0);
    for i in 1..=segments {
        let angle = i as f32 / segments as f32 * std::f32::consts::TAU;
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

fn rounded_rect(rect: Rect, roundness: f32, _segments: i32, color: Color) {
    let r = (rect.w.min(rect.h) * roundness).clamp(0.0, rect.w.min(rect.h) * 0.5);
    if r <= 0.5 {
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
        return;
    }
    draw_rectangle(rect.x + r, rect.y, rect.w - r * 2.0, rect.h, color);
    draw_rectangle(rect.x, rect.y + r, rect.w, rect.h - r * 2.0, color);
    draw_circle(rect.x + r, rect.y + r, r, color);
    draw_circle(rect.x + rect.w - r, rect.y + r, r, color);
    draw_circle(rect.x + r, rect.y + rect.h - r, r, color);
    draw_circle(rect.x + rect.w - r, rect.y + rect.h - r, r, color);
}

fn rounded_rect_lines(
    rect: Rect,
    roundness: f32,
    _segments: i32,
    thickness: f32,
    color: Color,
) {
    let r = (rect.w.min(rect.h) * roundness).clamp(0.0, rect.w.min(rect.h) * 0.5);
    if r <= 0.5 {
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, thickness, color);
        return;
    }
    draw_line(rect.x + r, rect.y, rect.x + rect.w - r, rect.y, thickness, color);
    draw_line(
        rect.x + r,
        rect.y + rect.h,
        rect.x + rect.w - r,
        rect.y + rect.h,
        thickness,
        color,
    );
    draw_line(rect.x, rect.y + r, rect.x, rect.y + rect.h - r, thickness, color);
    draw_line(
        rect.x + rect.w,
        rect.y + r,
        rect.x + rect.w,
        rect.y + rect.h - r,
        thickness,
        color,
    );
    arc(rect.x + r, rect.y + r, r, std::f32::consts::PI, std::f32::consts::PI * 1.5, thickness, color);
    arc(
        rect.x + rect.w - r,
        rect.y + r,
        r,
        std::f32::consts::PI * 1.5,
        std::f32::consts::TAU,
        thickness,
        color,
    );
    arc(rect.x + rect.w - r, rect.y + rect.h - r, r, 0.0, std::f32::consts::PI * 0.5, thickness, color);
    arc(
        rect.x + r,
        rect.y + rect.h - r,
        r,
        std::f32::consts::PI * 0.5,
        std::f32::consts::PI,
        thickness,
        color,
    );
}

fn arc(cx: f32, cy: f32, radius: f32, start: f32, end: f32, thickness: f32, color: Color) {
    let segments = 8;
    let mut previous = vec2(cx + start.cos() * radius, cy + start.sin() * radius);
    for i in 1..=segments {
        let angle = start + (end - start) * i as f32 / segments as f32;
        let next = vec2(cx + angle.cos() * radius, cy + angle.sin() * radius);
        draw_line(previous.x, previous.y, next.x, next.y, thickness, color);
        previous = next;
    }
}

fn bar(x: f32, y: f32, w: f32, h: f32, fraction: f32, color: Color) {
    rounded_rect(
        Rect::new(x, y, w, h),
        0.5,
        8,
        Color::new(0.02, 0.03, 0.08, 0.85),
    );
    let fill = (w - 3.0) * fraction.clamp(0.0, 1.0);
    if fill > 0.5 {
        rounded_rect(
            Rect::new(x + 1.5, y + 1.5, fill, h - 3.0),
            0.5,
            8,
            color,
        );
    }
    rounded_rect_lines(
        Rect::new(x, y, w, h),
        0.5,
        8,
        1.0,
        Color::new(0.42, 0.54, 0.78, 0.35),
    );
}

fn dim(amount: f32) {
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.005, 0.008, 0.03, amount),
    );
}

fn text(value: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(value, x, y, size, color);
}

fn center_text(value: &str, y: f32, size: f32, color: Color) {
    let dimensions = measure_text(value, None, size as u16, 1.0);
    draw_text(value, (screen_width() - dimensions.width) * 0.5, y, size, color);
}

fn draw_wrapped(
    value: &str,
    x: f32,
    y: f32,
    max_width: f32,
    size: f32,
    color: Color,
    max_lines: usize,
) {
    let mut line = String::new();
    let mut line_y = y;
    let mut lines = 0;
    for word in value.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{} {}", line, word)
        };
        if measure_text(&candidate, None, size as u16, 1.0).width > max_width {
            if !line.is_empty() {
                draw_text(&line, x, line_y, size, color);
                line_y += size * 1.35;
                lines += 1;
                if lines >= max_lines {
                    return;
                }
                line = word.to_owned();
            } else {
                line = candidate;
            }
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() && lines < max_lines {
        draw_text(&line, x, line_y, size, color);
    }
}

fn format_time(seconds: f32) -> String {
    let total = seconds.max(0.0) as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}
