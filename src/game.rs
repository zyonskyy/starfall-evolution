//! Core simulation: player, celestial evolution, auto-weapons, enemies, pickups.

use macroquad::prelude::*;
use std::f32::consts::TAU;

use crate::audio::Audio;
use crate::background::Background;
use crate::render;
use crate::rng::Rng;
use crate::ui;

pub const ENEMY_CAP: usize = 170;
pub const BULLET_CAP: usize = 340;
pub const ENEMY_BULLET_CAP: usize = 220;
pub const PICKUP_CAP: usize = 380;
pub const PARTICLE_CAP: usize = 720;
pub const TEXT_CAP: usize = 48;
pub const LIGHTNING_CAP: usize = 18;
pub const HOLE_CAP: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Menu,
    Playing,
    LevelUp,
    PathChoice,
    Paused,
    GameOver,
    Victory,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Asteroid,
    Moon,
    Planet,
    Star,
    Giant,
    BlackHole,
}

impl Stage {
    pub const ALL: [Stage; 6] = [
        Stage::Asteroid,
        Stage::Moon,
        Stage::Planet,
        Stage::Star,
        Stage::Giant,
        Stage::BlackHole,
    ];

    pub fn index(self) -> usize {
        match self {
            Stage::Asteroid => 0,
            Stage::Moon => 1,
            Stage::Planet => 2,
            Stage::Star => 3,
            Stage::Giant => 4,
            Stage::BlackHole => 5,
        }
    }

    pub fn threshold(self) -> f32 {
        match self {
            Stage::Asteroid => 0.0,
            Stage::Moon => 55.0,
            Stage::Planet => 180.0,
            Stage::Star => 520.0,
            Stage::Giant => 1_400.0,
            Stage::BlackHole => 3_200.0,
        }
    }

    pub fn next(self) -> Option<Stage> {
        match self {
            Stage::Asteroid => Some(Stage::Moon),
            Stage::Moon => Some(Stage::Planet),
            Stage::Planet => Some(Stage::Star),
            Stage::Star => Some(Stage::Giant),
            Stage::Giant => Some(Stage::BlackHole),
            Stage::BlackHole => None,
        }
    }

    pub fn for_mass(mass: f32) -> Stage {
        let mut result = Stage::Asteroid;
        for stage in Stage::ALL {
            if mass >= stage.threshold() {
                result = stage;
            }
        }
        result
    }

    pub fn name(self) -> &'static str {
        match self {
            Stage::Asteroid => "Asteroid",
            Stage::Moon => "Bulan",
            Stage::Planet => "Planet",
            Stage::Star => "Bintang",
            Stage::Giant => "Raksasa",
            Stage::BlackHole => "Lubang Hitam",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Stage::Asteroid => Color::new(0.62, 0.66, 0.78, 1.0),
            Stage::Moon => Color::new(0.78, 0.86, 1.0, 1.0),
            Stage::Planet => Color::new(0.32, 0.86, 0.92, 1.0),
            Stage::Star => Color::new(1.0, 0.82, 0.36, 1.0),
            Stage::Giant => Color::new(1.0, 0.45, 0.26, 1.0),
            Stage::BlackHole => Color::new(0.78, 0.42, 1.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Path {
    Cryo,
    Bio,
    War,
}

impl Path {
    pub const ALL: [Path; 3] = [Path::Cryo, Path::Bio, Path::War];

    pub fn name(self) -> &'static str {
        match self {
            Path::Cryo => "CRYO",
            Path::Bio => "BIO",
            Path::War => "WAR",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Path::Cryo => "Benteng Es",
            Path::Bio => "Cradle of Life",
            Path::War => "Planet Perang",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Path::Cryo => "Armor naik, musuh melambat. Bertahan hidup di tundra kosmik.",
            Path::Bio => "Regenerasi dan lifesteal. Tumbuh dari kehidupan bintang.",
            Path::War => "Damage dan crit tinggi. Menghancurkan segalanya.",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Path::Cryo => Color::new(0.44, 0.88, 1.0, 1.0),
            Path::Bio => Color::new(0.42, 1.0, 0.66, 1.0),
            Path::War => Color::new(1.0, 0.38, 0.42, 1.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponKind {
    Pulse,
    Orbit,
    Nova,
    Chain,
    Missile,
    Aura,
    Singularity,
}

impl WeaponKind {
    pub const ALL: [WeaponKind; 7] = [
        WeaponKind::Pulse,
        WeaponKind::Orbit,
        WeaponKind::Nova,
        WeaponKind::Chain,
        WeaponKind::Missile,
        WeaponKind::Aura,
        WeaponKind::Singularity,
    ];

    pub fn name(self) -> &'static str {
        match self {
            WeaponKind::Pulse => "Pulsa Quasar",
            WeaponKind::Orbit => "Halo Orbit",
            WeaponKind::Nova => "Nova",
            WeaponKind::Chain => "Busur Nebula",
            WeaponKind::Missile => "Rudal Komet",
            WeaponKind::Aura => "Aura Fros",
            WeaponKind::Singularity => "Singularitas",
        }
    }

    pub fn evolved_name(self) -> &'static str {
        match self {
            WeaponKind::Pulse => "Tombak Quasar",
            WeaponKind::Orbit => "Halo Fros",
            WeaponKind::Nova => "Supernova",
            WeaponKind::Chain => "Jaringan Kosmik",
            WeaponKind::Missile => "Hujan Komet",
            WeaponKind::Aura => "Cincin Horizon",
            WeaponKind::Singularity => "Maw Galaksi",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            WeaponKind::Pulse => "Menembak bolas plasma ke musuh terdekat secara otomatis.",
            WeaponKind::Orbit => "Pecahan es mengorbit tubuhmu dan meremukkan musuh.",
            WeaponKind::Nova => "Ledakan berkala di sekitarmu, merusak semua musuh.",
            WeaponKind::Chain => "Petir nebula melompat antar musuh.",
            WeaponKind::Missile => "Rudal komet homing dengan ledakan kecil.",
            WeaponKind::Aura => "Medan fros yang melambatkan dan menggerus musuh.",
            WeaponKind::Singularity => "Lubang hitam mini menarik dan mencabik musuh.",
        }
    }

    pub fn color(self) -> Color {
        match self {
            WeaponKind::Pulse => Color::new(0.48, 0.92, 1.0, 1.0),
            WeaponKind::Orbit => Color::new(0.66, 0.86, 1.0, 1.0),
            WeaponKind::Nova => Color::new(1.0, 0.72, 0.34, 1.0),
            WeaponKind::Chain => Color::new(0.72, 0.58, 1.0, 1.0),
            WeaponKind::Missile => Color::new(1.0, 0.52, 0.62, 1.0),
            WeaponKind::Aura => Color::new(0.44, 1.0, 0.88, 1.0),
            WeaponKind::Singularity => Color::new(0.82, 0.40, 1.0, 1.0),
        }
    }

    pub fn unlock_stage(self) -> Stage {
        match self {
            WeaponKind::Pulse | WeaponKind::Orbit => Stage::Asteroid,
            WeaponKind::Nova | WeaponKind::Chain => Stage::Moon,
            WeaponKind::Missile | WeaponKind::Aura => Stage::Planet,
            WeaponKind::Singularity => Stage::Star,
        }
    }

    pub fn max_level(self) -> u32 {
        5
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Drifter,
    Swarm,
    Shooter,
    Brute,
    Splitter,
    Boss,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickupKind {
    Xp,
    Mass,
    Heal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BulletKind {
    Pulse,
    Missile,
}

#[derive(Clone, Copy)]
pub struct Stats {
    pub damage: f32,
    pub attack_speed: f32,
    pub move_speed: f32,
    pub armor: f32,
    pub crit: f32,
    pub crit_mult: f32,
    pub pickup: f32,
    pub xp_gain: f32,
    pub mass_gain: f32,
    pub regen: f32,
    pub area: f32,
    pub proj_speed: f32,
    pub lifesteal: f32,
    pub slow_power: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            damage: 1.0,
            attack_speed: 1.0,
            move_speed: 255.0,
            armor: 0.0,
            crit: 0.05,
            crit_mult: 2.0,
            pickup: 82.0,
            xp_gain: 1.0,
            mass_gain: 1.0,
            regen: 0.0,
            area: 1.0,
            proj_speed: 1.0,
            lifesteal: 0.0,
            slow_power: 0.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Weapon {
    pub kind: WeaponKind,
    pub level: u32,
    pub evolved: bool,
    pub timer: f32,
}

impl Weapon {
    pub fn new(kind: WeaponKind) -> Self {
        Self {
            kind,
            level: 1,
            evolved: false,
            timer: 0.0,
        }
    }

    pub fn display_name(&self) -> &'static str {
        if self.evolved {
            self.kind.evolved_name()
        } else {
            self.kind.name()
        }
    }
}

pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub mass: f32,
    pub stage: Stage,
    pub path: Option<Path>,
    pub path_mastery: bool,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub stats: Stats,
    pub weapons: Vec<Weapon>,
    pub dash_cd: f32,
    pub dash_time: f32,
    pub dash_dir: Vec2,
    pub invuln: f32,
    pub hit_flash: f32,
    pub facing: f32,
    pub orbit_angle: f32,
    pub aura_timer: f32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            radius: 16.0,
            hp: 120.0,
            max_hp: 120.0,
            mass: 0.0,
            stage: Stage::Asteroid,
            path: None,
            path_mastery: false,
            level: 1,
            xp: 0.0,
            xp_next: 20.0,
            stats: Stats::default(),
            weapons: vec![Weapon::new(WeaponKind::Pulse)],
            dash_cd: 0.0,
            dash_time: 0.0,
            dash_dir: Vec2::new(0.0, -1.0),
            invuln: 0.0,
            hit_flash: 0.0,
            facing: -TAU * 0.25,
            orbit_angle: 0.0,
            aura_timer: 0.0,
        }
    }

    pub fn body_radius(mass: f32) -> f32 {
        15.0 + (mass.max(0.0).sqrt() * 0.52).min(14.0)
    }

    pub fn accent(&self) -> Color {
        self.path.map(|p| p.color()).unwrap_or_else(|| self.stage.color())
    }

    pub fn xp_fraction(&self) -> f32 {
        if self.xp_next <= 0.0 {
            0.0
        } else {
            (self.xp / self.xp_next).clamp(0.0, 1.0)
        }
    }

    pub fn stage_fraction(&self) -> f32 {
        match self.stage.next() {
            Some(next) => {
                let base = self.stage.threshold();
                let span = (next.threshold() - base).max(1.0);
                ((self.mass - base) / span).clamp(0.0, 1.0)
            }
            None => 1.0,
        }
    }
}

#[derive(Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub damage: f32,
    pub speed: f32,
    pub mass: f32,
    pub xp: f32,
    pub hit_flash: f32,
    pub slow: f32,
    pub orbit_cd: f32,
    pub aura_cd: f32,
    pub sing_cd: f32,
    pub shoot_cd: f32,
    pub summon_cd: f32,
    pub seed: f32,
    pub elite: bool,
    pub dead: bool,
}

pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub damage: f32,
    pub life: f32,
    pub color: Color,
    pub kind: BulletKind,
    pub homing: bool,
    pub crit: bool,
}

pub struct EnemyBullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub damage: f32,
    pub life: f32,
    pub color: Color,
}

pub struct Pickup {
    pub kind: PickupKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub value: f32,
    pub life: f32,
    pub seed: f32,
}

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Color,
    pub drag: f32,
}

pub struct FloatingText {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub text: String,
    pub color: Color,
    pub size: f32,
}

pub struct Lightning {
    pub points: Vec<Vec2>,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
}

pub struct BlackHole {
    pub pos: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub radius: f32,
    pub dps: f32,
    pub tick: f32,
}

pub struct PendingAoe {
    pub pos: Vec2,
    pub radius: f32,
    pub damage: f32,
    pub slow: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Passive {
    Damage,
    AttackSpeed,
    MoveSpeed,
    MaxHp,
    Pickup,
    Crit,
    Armor,
    Regen,
    XpGain,
    MassGain,
    Area,
    ProjSpeed,
    Lifesteal,
}

impl Passive {
    pub const ALL: [Passive; 13] = [
        Passive::Damage,
        Passive::AttackSpeed,
        Passive::MoveSpeed,
        Passive::MaxHp,
        Passive::Pickup,
        Passive::Crit,
        Passive::Armor,
        Passive::Regen,
        Passive::XpGain,
        Passive::MassGain,
        Passive::Area,
        Passive::ProjSpeed,
        Passive::Lifesteal,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Passive::Damage => "Inti Energi",
            Passive::AttackSpeed => "Pulsar Cepat",
            Passive::MoveSpeed => "Drift Ringan",
            Passive::MaxHp => "Kerak Bintang",
            Passive::Pickup => "Gravitasi Kolektor",
            Passive::Crit => "Fokus Kritikal",
            Passive::Armor => "Perisai Meteor",
            Passive::Regen => "Regenerasi Nebula",
            Passive::XpGain => "Memori Kosmik",
            Passive::MassGain => "Nafsu Devour",
            Passive::Area => "Medan Luas",
            Passive::ProjSpeed => "Akselerasi Plasma",
            Passive::Lifesteal => "Sifon Kehidupan",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Passive::Damage => "+12% damage semua senjata.",
            Passive::AttackSpeed => "+10% kecepatan serang.",
            Passive::MoveSpeed => "+18 kecepatan gerak.",
            Passive::MaxHp => "+26 max hull dan heal 26.",
            Passive::Pickup => "+30 radius tarik material.",
            Passive::Crit => "+5% peluang crit.",
            Passive::Armor => "+3 armor (mengurangi damage masuk).",
            Passive::Regen => "+0.4 hull per detik.",
            Passive::XpGain => "+15% perolehan XP.",
            Passive::MassGain => "+15% perolehan massa.",
            Passive::Area => "+10% radius area serangan.",
            Passive::ProjSpeed => "+12% kecepatan proyektil.",
            Passive::Lifesteal => "+0.8% damage menjadi hull.",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Passive::Damage => Color::new(1.0, 0.56, 0.40, 1.0),
            Passive::AttackSpeed => Color::new(1.0, 0.82, 0.42, 1.0),
            Passive::MoveSpeed => Color::new(0.56, 0.90, 1.0, 1.0),
            Passive::MaxHp => Color::new(0.56, 1.0, 0.68, 1.0),
            Passive::Pickup => Color::new(1.0, 0.78, 0.46, 1.0),
            Passive::Crit => Color::new(1.0, 0.48, 0.64, 1.0),
            Passive::Armor => Color::new(0.62, 0.74, 1.0, 1.0),
            Passive::Regen => Color::new(0.48, 1.0, 0.82, 1.0),
            Passive::XpGain => Color::new(0.74, 0.64, 1.0, 1.0),
            Passive::MassGain => Color::new(1.0, 0.66, 0.34, 1.0),
            Passive::Area => Color::new(0.66, 0.92, 1.0, 1.0),
            Passive::ProjSpeed => Color::new(0.72, 0.86, 1.0, 1.0),
            Passive::Lifesteal => Color::new(1.0, 0.52, 0.62, 1.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UpgradeKind {
    NewWeapon(WeaponKind),
    LevelWeapon(WeaponKind),
    EvolveWeapon(WeaponKind),
    Passive(Passive),
    PathMastery,
    Heal,
}

#[derive(Clone)]
pub struct Upgrade {
    pub kind: UpgradeKind,
    pub title: String,
    pub description: String,
    pub color: Color,
    pub tag: &'static str,
    pub weight: f32,
}

pub struct Game {
    pub mode: Mode,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub enemy_bullets: Vec<EnemyBullet>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub texts: Vec<FloatingText>,
    pub lightnings: Vec<Lightning>,
    pub black_holes: Vec<BlackHole>,
    pub pending_aoe: Vec<PendingAoe>,
    pub choices: Vec<Upgrade>,
    pub pending_levels: u32,
    pub time: f32,
    pub run_time: f32,
    pub kills: u32,
    pub essence: u32,
    pub spawn_timer: f32,
    pub mote_timer: f32,
    pub boss_timer: f32,
    pub shake: f32,
    pub shake_offset: Vec2,
    pub flash: f32,
    pub flash_color: Color,
    pub banner: Option<(String, f32)>,
    pub best_time: f32,
    pub best_kills: u32,
    pub shoot_sfx_cd: f32,
    pub hit_sfx_cd: f32,
    pub rng: Rng,
    pub bg: Background,
    pub audio: Audio,
}

impl Game {
    pub async fn new() -> Self {
        let audio = Audio::new().await;
        let game = Self {
            mode: Mode::Menu,
            player: Player::new(),
            enemies: Vec::with_capacity(ENEMY_CAP),
            bullets: Vec::with_capacity(BULLET_CAP),
            enemy_bullets: Vec::with_capacity(ENEMY_BULLET_CAP),
            pickups: Vec::with_capacity(PICKUP_CAP),
            particles: Vec::with_capacity(PARTICLE_CAP),
            texts: Vec::with_capacity(TEXT_CAP),
            lightnings: Vec::with_capacity(LIGHTNING_CAP),
            black_holes: Vec::with_capacity(HOLE_CAP),
            pending_aoe: Vec::with_capacity(16),
            choices: Vec::with_capacity(3),
            pending_levels: 0,
            time: 0.0,
            run_time: 0.0,
            kills: 0,
            essence: 0,
            spawn_timer: 0.4,
            mote_timer: 1.0,
            boss_timer: 120.0,
            shake: 0.0,
            shake_offset: Vec2::ZERO,
            flash: 0.0,
            flash_color: Color::new(1.0, 0.3, 0.35, 1.0),
            banner: None,
            best_time: 0.0,
            best_kills: 0,
            shoot_sfx_cd: 0.0,
            hit_sfx_cd: 0.0,
            rng: Rng::new(0xC0FF_EE12_3456_789A),
            bg: Background::new(0xC0FF_EE12_3456_789A),
            audio,
        };
        game.audio.start_music();
        game
    }

    pub fn zoom(&self) -> f32 {
        (screen_width().min(screen_height()) / 760.0).clamp(0.75, 1.65)
    }

    pub fn view_half(&self) -> Vec2 {
        let zoom = self.zoom();
        vec2(screen_width() * 0.5 / zoom, screen_height() * 0.5 / zoom) + vec2(130.0, 130.0)
    }

    pub fn visible(&self, pos: Vec2, radius: f32) -> bool {
        let half = self.view_half();
        let delta = pos - self.player.pos;
        delta.x.abs() < half.x + radius && delta.y.abs() < half.y + radius
    }

    pub fn start_run(&mut self) {
        self.player = Player::new();
        self.enemies.clear();
        self.bullets.clear();
        self.enemy_bullets.clear();
        self.pickups.clear();
        self.particles.clear();
        self.texts.clear();
        self.lightnings.clear();
        self.black_holes.clear();
        self.pending_aoe.clear();
        self.choices.clear();
        self.pending_levels = 0;
        self.run_time = 0.0;
        self.kills = 0;
        self.essence = 0;
        self.spawn_timer = 0.35;
        self.mote_timer = 0.8;
        self.boss_timer = 120.0;
        self.shake = 0.0;
        self.shake_offset = Vec2::ZERO;
        self.flash = 0.0;
        self.mode = Mode::Playing;
        self.banner = Some(("MULAI: ASTEROID".to_owned(), 2.6));
        self.burst(self.player.pos, Stage::Asteroid.color(), 18, 190.0, 3.0);
        self.audio.play(&self.audio.evolve, 0.5);
    }

    pub fn draw(&self) {
        set_default_camera();
        self.bg.draw(self.player.pos, self.time);
        render::draw_world(self);
        render::draw_overlay_fx(self);
        ui::draw(self);
    }
}

impl Game {
    pub fn update(&mut self, dt: f32) {
        let dt = dt.min(0.05);
        self.time += dt;
        self.shake = (self.shake - dt * 22.0).max(0.0);
        self.flash = (self.flash - dt * 3.4).max(0.0);
        self.shoot_sfx_cd = (self.shoot_sfx_cd - dt).max(0.0);
        self.hit_sfx_cd = (self.hit_sfx_cd - dt).max(0.0);
        if let Some((_, timer)) = &mut self.banner {
            *timer -= dt;
        }
        let banner_expired = matches!(&self.banner, Some((_, timer)) if *timer <= 0.0);
        if banner_expired {
            self.banner = None;
        }

        match self.mode {
            Mode::Menu => {
                let start = ui::pointer_pressed()
                    .map(|p| ui::start_rect().contains(p))
                    .unwrap_or(false);
                if start || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    self.start_run();
                }
            }
            Mode::Playing => {
                if let Some(p) = ui::pointer_pressed() {
                    if ui::pause_rect().contains(p) {
                        self.mode = Mode::Paused;
                        return;
                    }
                    if ui::dash_rect().contains(p) {
                        self.try_dash();
                    }
                }
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                    self.mode = Mode::Paused;
                    return;
                }
                self.update_playing(dt);
            }
            Mode::LevelUp => self.handle_levelup_input(),
            Mode::PathChoice => self.handle_path_input(),
            Mode::Paused => {
                let mut resume = is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::P)
                    || is_key_pressed(KeyCode::Enter);
                let mut to_menu = false;
                if let Some(p) = ui::pointer_pressed() {
                    let (left, right) = ui::two_button_rects();
                    if left.contains(p) {
                        resume = true;
                    }
                    if right.contains(p) {
                        to_menu = true;
                    }
                }
                if to_menu {
                    self.mode = Mode::Menu;
                } else if resume {
                    self.mode = Mode::Playing;
                }
            }
            Mode::GameOver | Mode::Victory => {
                let mut restart = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::R);
                let mut to_menu = is_key_pressed(KeyCode::Escape);
                if let Some(p) = ui::pointer_pressed() {
                    let (left, right) = ui::two_button_rects();
                    if left.contains(p) {
                        restart = true;
                    }
                    if right.contains(p) {
                        to_menu = true;
                    }
                }
                if restart {
                    self.start_run();
                } else if to_menu {
                    self.mode = Mode::Menu;
                }
            }
        }
    }

    fn handle_levelup_input(&mut self) {
        let count = self.choices.len();
        let mut chosen: Option<usize> = None;
        if let Some(p) = ui::pointer_pressed() {
            chosen = ui::choice_index(p, count);
        }
        if is_key_pressed(KeyCode::Key1) {
            chosen = Some(0);
        }
        if is_key_pressed(KeyCode::Key2) && count > 1 {
            chosen = Some(1);
        }
        if is_key_pressed(KeyCode::Key3) && count > 2 {
            chosen = Some(2);
        }
        if let Some(index) = chosen {
            if index < self.choices.len() {
                let upgrade = self.choices[index].clone();
                self.apply_upgrade(&upgrade);
                self.choices.clear();
                self.pending_levels = self.pending_levels.saturating_sub(1);
                self.advance_after_choice();
            }
        }
    }

    fn handle_path_input(&mut self) {
        let mut chosen: Option<Path> = None;
        if let Some(p) = ui::pointer_pressed() {
            if let Some(index) = ui::choice_index(p, Path::ALL.len()) {
                chosen = Some(Path::ALL[index]);
            }
        }
        if is_key_pressed(KeyCode::Key1) {
            chosen = Some(Path::Cryo);
        }
        if is_key_pressed(KeyCode::Key2) {
            chosen = Some(Path::Bio);
        }
        if is_key_pressed(KeyCode::Key3) {
            chosen = Some(Path::War);
        }
        if let Some(path) = chosen {
            self.apply_path(path);
            self.advance_after_choice();
        }
    }

    fn advance_after_choice(&mut self) {
        if self.player.stage == Stage::BlackHole {
            self.end_run(true);
        } else if self.player.path.is_none() && self.player.stage.index() >= Stage::Moon.index() {
            self.mode = Mode::PathChoice;
        } else if self.pending_levels > 0 {
            self.open_levelup();
        } else {
            self.mode = Mode::Playing;
        }
    }

    fn open_levelup(&mut self) {
        self.choices = self.generate_choices();
        if self.choices.is_empty() {
            self.mode = Mode::Playing;
        } else {
            self.mode = Mode::LevelUp;
        }
    }

    fn update_playing(&mut self, dt: f32) {
        self.run_time += dt;
        self.player.invuln = (self.player.invuln - dt).max(0.0);
        self.player.hit_flash = (self.player.hit_flash - dt).max(0.0);
        self.player.dash_cd = (self.player.dash_cd - dt).max(0.0);
        self.player.dash_time = (self.player.dash_time - dt).max(0.0);

        let dir = self.move_input();
        if is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::LeftShift)
            || is_key_pressed(KeyCode::RightShift)
        {
            self.try_dash();
        }

        let stats = self.player.stats;
        if self.player.dash_time > 0.0 {
            self.player.vel = self.player.dash_dir * stats.move_speed * 3.6;
        } else {
            let target = dir * stats.move_speed;
            let delta = target - self.player.vel;
            let max_step = 2_300.0 * dt;
            if delta.length_squared() > max_step * max_step {
                self.player.vel += delta.normalize() * max_step;
            } else {
                self.player.vel = target;
            }
        }
        self.player.pos += self.player.vel * dt;
        self.player.radius = Player::body_radius(self.player.mass);

        if dir.length_squared() > 0.01 {
            self.player.facing = dir.y.atan2(dir.x);
        } else if let Some(index) = self.nearest_enemy(self.player.pos, 900.0) {
            let to = self.enemies[index].pos - self.player.pos;
            if to.length_squared() > 0.01 {
                self.player.facing = to.y.atan2(to.x);
            }
        }

        if stats.regen > 0.0 {
            self.player.hp = (self.player.hp + stats.regen * dt).min(self.player.max_hp);
        }

        // Engine trail / stardust wake.
        if self.rng.chance(0.55) {
            let color = self.player.accent();
            let p = self.player.pos - self.player.vel.normalize_or_zero() * self.player.radius;
            self.particle(p, -self.player.vel * 0.08, color, 0.55, 2.6, 1.5);
        }

        self.update_spawning(dt);
        self.update_weapons(dt);
        self.update_black_holes(dt);
        self.update_enemies(dt);
        self.update_bullets(dt);
        self.update_enemy_bullets(dt);
        self.update_pickups(dt);
        self.update_particles(dt);
        self.process_pending_aoe();

        if Stage::for_mass(self.player.mass) != self.player.stage {
            self.add_mass(0.0);
        }
        if self.player.stage == Stage::BlackHole {
            self.end_run(true);
            return;
        }
        if self.mode == Mode::Playing && self.pending_levels > 0 {
            self.open_levelup();
        }

        if self.player.hp <= 0.0 {
            self.end_run(false);
            return;
        }

        if self.shake > 0.0 {
            let amount = self.shake;
            self.shake_offset = vec2(
                self.rng.range(-amount, amount),
                self.rng.range(-amount, amount),
            );
        } else {
            self.shake_offset = Vec2::ZERO;
        }
    }

    fn move_input(&self) -> Vec2 {
        let mut dir = Vec2::ZERO;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }
        if dir.length_squared() > 0.0 {
            return dir.normalize();
        }

        let center = vec2(screen_width() * 0.5, screen_height() * 0.5);
        let dash = ui::dash_rect();
        let pause = ui::pause_rect();
        for touch in touches() {
            let active = matches!(
                touch.phase,
                TouchPhase::Started | TouchPhase::Stationary | TouchPhase::Moved
            );
            if !active || dash.contains(touch.position) || pause.contains(touch.position) {
                continue;
            }
            let delta = touch.position - center;
            if delta.length_squared() > 24.0 * 24.0 {
                return delta.normalize();
            }
        }
        Vec2::ZERO
    }

    fn try_dash(&mut self) {
        if self.player.dash_cd > 0.0 || self.player.dash_time > 0.0 {
            return;
        }
        let dir = self.move_input();
        let dir = if dir.length_squared() > 0.01 {
            dir
        } else {
            vec2(self.player.facing.cos(), self.player.facing.sin())
        };
        self.player.dash_dir = dir;
        self.player.dash_time = 0.17;
        self.player.dash_cd = 2.4;
        self.player.invuln = self.player.invuln.max(0.28);
        self.audio.play(&self.audio.dash, 0.42);
        self.shake = self.shake.max(3.0);
        for _ in 0..14 {
            let drift = self.rng.unit_vec() * self.rng.range(10.0, 90.0);
            let velocity = -dir * self.rng.range(80.0, 300.0) + drift;
            let offset = self.rng.unit_vec() * self.rng.range(0.0, 16.0);
            let position = self.player.pos + offset;
            let accent = self.player.accent();
            let life = self.rng.range(0.25, 0.6);
            let size = self.rng.range(1.5, 4.0);
            self.particle(position, velocity, accent, life, size, 3.0);
        }
    }

    fn nearest_enemy(&self, pos: Vec2, max_distance: f32) -> Option<usize> {
        let mut best = None;
        let mut best_distance = max_distance * max_distance;
        for (index, enemy) in self.enemies.iter().enumerate() {
            if enemy.dead {
                continue;
            }
            let distance = (enemy.pos - pos).length_squared();
            if distance < best_distance {
                best_distance = distance;
                best = Some(index);
            }
        }
        best
    }

    fn hurt_player(&mut self, amount: f32) {
        if self.player.invuln > 0.0 || self.player.dash_time > 0.0 {
            return;
        }
        let damage = (amount - self.player.stats.armor).max(1.0);
        self.player.hp -= damage;
        self.player.invuln = 0.62;
        self.player.hit_flash = 0.32;
        self.flash = 0.55;
        self.flash_color = Color::new(1.0, 0.22, 0.32, 1.0);
        self.shake = self.shake.max(11.0);
        self.audio.play(&self.audio.hurt, 0.55);
        for _ in 0..16 {
            let velocity = self.rng.unit_vec() * self.rng.range(40.0, 240.0);
            let life = self.rng.range(0.2, 0.55);
            let size = self.rng.range(1.5, 4.0);
            self.particle(
                self.player.pos,
                velocity,
                Color::new(1.0, 0.45, 0.5, 1.0),
                life,
                size,
                2.5,
            );
        }
        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.end_run(false);
        }
    }

    fn add_mass(&mut self, amount: f32) {
        self.player.mass += amount * self.player.stats.mass_gain;
        let target = Stage::for_mass(self.player.mass);
        while self.player.stage != target {
            let Some(next) = self.player.stage.next() else {
                break;
            };
            self.player.stage = next;
            self.on_stage_up(next);
            if self.mode != Mode::Playing {
                break;
            }
        }
    }

    fn gain_xp(&mut self, amount: f32) {
        self.player.xp += amount * self.player.stats.xp_gain;
        while self.player.xp >= self.player.xp_next {
            self.player.xp -= self.player.xp_next;
            self.player.level += 1;
            self.player.xp_next =
                12.0 + self.player.level as f32 * 7.0 + self.player.level as f32 * self.player.level as f32 * 0.55;
            self.pending_levels += 1;
            let heal = self.player.max_hp * 0.06;
            self.player.hp = (self.player.hp + heal).min(self.player.max_hp);
            self.audio.play(&self.audio.levelup, 0.55);
            self.burst(self.player.pos, Color::new(0.62, 0.92, 1.0, 1.0), 20, 220.0, 3.0);
        }
    }

    fn on_stage_up(&mut self, stage: Stage) {
        let (hp_bonus, heal, damage, attack_speed, speed, area, armor) = match stage {
            Stage::Moon => (22.0, 30.0, 0.0, 0.0, 8.0, 0.0, 0.0),
            Stage::Planet => (38.0, 45.0, 0.0, 0.0, 0.0, 0.06, 0.0),
            Stage::Star => (0.0, 60.0, 0.15, 0.10, 0.0, 0.0, 0.0),
            Stage::Giant => (85.0, 80.0, 0.18, 0.0, 0.0, 0.0, 2.0),
            Stage::BlackHole => (0.0, 9_999.0, 0.30, 0.15, 0.0, 0.10, 4.0),
            Stage::Asteroid => (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        };
        {
            let player = &mut self.player;
            player.max_hp += hp_bonus;
            player.hp = (player.hp + heal).min(player.max_hp);
            player.stats.damage += damage;
            player.stats.attack_speed += attack_speed;
            player.stats.move_speed += speed;
            player.stats.area += area;
            player.stats.armor += armor;
            player.radius = Player::body_radius(player.mass);
        }
        self.banner = Some((format!("EVOLUSI: {}", stage.name().to_uppercase()), 3.2));
        self.audio.play(&self.audio.evolve, 0.65);
        self.flash = 0.45;
        self.flash_color = stage.color();
        self.shake = self.shake.max(13.0);
        self.burst(self.player.pos, stage.color(), 40, 330.0, 4.2);

        if stage == Stage::Moon && self.player.path.is_none() {
            self.mode = Mode::PathChoice;
        }
        if stage == Stage::BlackHole {
            self.end_run(true);
        }
    }

    fn apply_path(&mut self, path: Path) {
        self.player.path = Some(path);
        match path {
            Path::Cryo => {
                self.player.stats.armor += 4.0;
                self.player.stats.slow_power += 0.18;
                self.player.max_hp += 24.0;
                self.player.hp = (self.player.hp + 40.0).min(self.player.max_hp);
            }
            Path::Bio => {
                self.player.stats.regen += 1.4;
                self.player.stats.lifesteal += 0.02;
                self.player.max_hp += 30.0;
                self.player.hp = (self.player.hp + 55.0).min(self.player.max_hp);
            }
            Path::War => {
                self.player.stats.damage += 0.24;
                self.player.stats.crit += 0.05;
                self.player.hp = (self.player.hp + 30.0).min(self.player.max_hp);
            }
        }
        self.banner = Some((format!("JALUR {} AKTIF", path.name()), 3.0));
        self.audio.play(&self.audio.evolve, 0.7);
        self.flash = 0.5;
        self.flash_color = path.color();
        self.shake = self.shake.max(12.0);
        self.burst(self.player.pos, path.color(), 46, 360.0, 4.4);
    }

    fn end_run(&mut self, victory: bool) {
        if self.mode == Mode::GameOver || self.mode == Mode::Victory {
            return;
        }
        self.best_time = self.best_time.max(self.run_time);
        self.best_kills = self.best_kills.max(self.kills);
        if victory {
            self.mode = Mode::Victory;
            self.banner = Some(("LUBANG HITAM TERCAPAI".to_owned(), 4.0));
            self.audio.play(&self.audio.evolve, 0.8);
            self.flash = 0.8;
            self.flash_color = Color::new(0.75, 0.45, 1.0, 1.0);
            self.shake = 22.0;
            self.burst(self.player.pos, Color::new(0.75, 0.45, 1.0, 1.0), 90, 520.0, 5.0);
        } else {
            self.mode = Mode::GameOver;
            self.banner = Some(("HULL HANCUR".to_owned(), 3.0));
            self.audio.play(&self.audio.explode, 0.8);
            self.flash = 0.75;
            self.flash_color = Color::new(1.0, 0.2, 0.28, 1.0);
            self.shake = 18.0;
            self.burst(self.player.pos, Color::new(1.0, 0.42, 0.35, 1.0), 55, 420.0, 4.5);
        }
    }
}

impl Game {
    fn update_spawning(&mut self, dt: f32) {
        self.spawn_timer -= dt;
        let interval = (0.9 - self.run_time * 0.0065).max(0.15);
        while self.spawn_timer <= 0.0 && self.enemies.len() < ENEMY_CAP {
            self.spawn_timer += interval;
            self.spawn_enemy(None);
        }

        self.mote_timer -= dt;
        if self.mote_timer <= 0.0 && self.pickups.len() < PICKUP_CAP {
            self.mote_timer = 0.85;
            let angle = self.rng.range(0.0, TAU);
            let distance = self.rng.range(220.0, 560.0);
            let pos = self.player.pos + vec2(angle.cos(), angle.sin()) * distance;
            let value = self.rng.range(1.0, 3.2);
            self.spawn_pickup(PickupKind::Mass, pos, value);
        }

        self.boss_timer -= dt;
        if self.boss_timer <= 0.0 {
            self.boss_timer += 120.0;
            let boss_alive = self.enemies.iter().any(|e| e.kind == EnemyKind::Boss && !e.dead);
            if !boss_alive && self.enemies.len() < ENEMY_CAP {
                self.spawn_boss();
            }
        }
    }

    fn spawn_enemy(&mut self, forced: Option<EnemyKind>) {
        if self.enemies.len() >= ENEMY_CAP {
            return;
        }
        let t = self.run_time;
        let table = [
            (EnemyKind::Drifter, 1.0),
            (EnemyKind::Swarm, if t > 15.0 { 0.95 } else { 0.0 }),
            (EnemyKind::Shooter, if t > 45.0 { 0.55 } else { 0.0 }),
            (EnemyKind::Brute, if t > 80.0 { 0.36 } else { 0.0 }),
            (EnemyKind::Splitter, if t > 110.0 { 0.32 } else { 0.0 }),
        ];
        let kind = if let Some(kind) = forced {
            kind
        } else {
            let total: f32 = table.iter().map(|(_, weight)| *weight).sum();
            let mut roll = self.rng.range(0.0, total);
            let mut picked = EnemyKind::Drifter;
            for (candidate, weight) in table {
                if roll <= weight {
                    picked = candidate;
                    break;
                }
                roll -= weight;
            }
            picked
        };

        let elite = forced.is_none()
            && kind != EnemyKind::Boss
            && self.rng.chance((0.012 + t * 0.00035).min(0.16));
        let hp_scale = 1.0 + t * 0.012 + self.player.stage.index() as f32 * 0.12;
        let damage_scale = 1.0 + t * 0.006;
        let speed_scale = 1.0 + t * 0.0015;

        let (hp, speed, radius, damage, mass, xp) = match kind {
            EnemyKind::Drifter => (12.0, 62.0, 12.0, 8.0, 4.0, 3.0),
            EnemyKind::Swarm => (6.0, 94.0, 8.0, 4.5, 2.0, 2.0),
            EnemyKind::Shooter => (20.0, 46.0, 13.0, 9.0, 6.0, 5.0),
            EnemyKind::Brute => (68.0, 32.0, 24.0, 18.0, 15.0, 12.0),
            EnemyKind::Splitter => (42.0, 44.0, 17.0, 10.0, 9.0, 8.0),
            EnemyKind::Boss => (620.0, 34.0, 46.0, 30.0, 220.0, 180.0),
        };

        let mut enemy = Enemy {
            kind,
            pos: self.spawn_position(),
            vel: Vec2::ZERO,
            hp: hp * hp_scale,
            max_hp: hp * hp_scale,
            radius,
            damage: damage * damage_scale,
            speed: speed * speed_scale,
            mass,
            xp,
            hit_flash: 0.0,
            slow: 0.0,
            orbit_cd: 0.0,
            aura_cd: 0.0,
            sing_cd: 0.0,
            shoot_cd: self.rng.range(1.0, 2.4),
            summon_cd: 7.0,
            seed: self.rng.range(0.0, TAU),
            elite,
            dead: false,
        };

        if elite {
            enemy.hp *= 3.2;
            enemy.max_hp *= 3.2;
            enemy.radius *= 1.35;
            enemy.damage *= 1.4;
            enemy.mass *= 3.0;
            enemy.xp *= 4.0;
        }
        self.enemies.push(enemy);
    }

    fn spawn_boss(&mut self) {
        let t = self.run_time;
        let hp_scale = 1.0 + t * 0.012 + self.player.stage.index() as f32 * 0.12;
        let enemy = Enemy {
            kind: EnemyKind::Boss,
            pos: self.spawn_position(),
            vel: Vec2::ZERO,
            hp: 620.0 * hp_scale,
            max_hp: 620.0 * hp_scale,
            radius: 46.0,
            damage: 30.0 * (1.0 + t * 0.006),
            speed: 34.0,
            mass: 220.0,
            xp: 180.0,
            hit_flash: 0.0,
            slow: 0.0,
            orbit_cd: 0.0,
            aura_cd: 0.0,
            sing_cd: 0.0,
            shoot_cd: 2.0,
            summon_cd: 6.0,
            seed: self.rng.range(0.0, TAU),
            elite: false,
            dead: false,
        };
        self.enemies.push(enemy);
        self.banner = Some(("ANCAMAN: GALACTIC WARDEN".to_owned(), 3.4));
        self.audio.play(&self.audio.boss, 0.7);
        self.shake = self.shake.max(14.0);
    }

    fn spawn_position(&mut self) -> Vec2 {
        let half = self.view_half();
        let base = half.length() * 0.66 + 100.0;
        let angle = self.rng.range(0.0, TAU);
        let distance = self.rng.range(base, base + 240.0);
        self.player.pos + vec2(angle.cos(), angle.sin()) * distance
    }

    fn update_weapons(&mut self, dt: f32) {
        let stats = self.player.stats;
        let mut actions: [Option<(WeaponKind, u32, bool)>; 8] = [None; 8];
        let mut count = 0;
        for weapon in &mut self.player.weapons {
            if matches!(weapon.kind, WeaponKind::Orbit | WeaponKind::Aura) {
                continue;
            }
            weapon.timer -= dt * stats.attack_speed;
            if weapon.timer <= 0.0 {
                weapon.timer += weapon_cooldown(weapon.kind, weapon.level, weapon.evolved);
                if count < actions.len() {
                    actions[count] = Some((weapon.kind, weapon.level, weapon.evolved));
                    count += 1;
                }
            }
        }
        for action in actions.into_iter().flatten() {
            self.fire_weapon(action.0, action.1, action.2);
        }
        self.update_orbit(dt);
        self.update_aura(dt);
    }

    fn fire_weapon(&mut self, kind: WeaponKind, level: u32, evolved: bool) {
        match kind {
            WeaponKind::Pulse => self.fire_pulse(level, evolved),
            WeaponKind::Nova => self.fire_nova(level, evolved),
            WeaponKind::Chain => self.fire_chain(level, evolved),
            WeaponKind::Missile => self.fire_missiles(level, evolved),
            WeaponKind::Singularity => self.fire_singularity(level, evolved),
            WeaponKind::Orbit | WeaponKind::Aura => {}
        }
    }

    fn fire_pulse(&mut self, level: u32, evolved: bool) {
        let Some(target) = self.nearest_enemy(self.player.pos, 760.0) else {
            return;
        };
        let target_pos = self.enemies[target].pos;
        let base_angle = (target_pos - self.player.pos).y.atan2((target_pos - self.player.pos).x);
        let count = (1 + level / 2 + if evolved { 2 } else { 0 }) as usize;
        let base_damage = (6.0 + 3.5 * level as f32) * if evolved { 2.0 } else { 1.0 };
        let speed = 560.0 * self.player.stats.proj_speed;
        let color = WeaponKind::Pulse.color();

        for i in 0..count {
            if self.bullets.len() >= BULLET_CAP {
                break;
            }
            let spread = if count > 1 {
                (i as f32 - (count - 1) as f32 * 0.5) * 0.10
            } else {
                0.0
            };
            let angle = base_angle + spread;
            let (damage, crit) = self.roll_damage(base_damage);
            let dir = vec2(angle.cos(), angle.sin());
            self.bullets.push(Bullet {
                pos: self.player.pos + dir * (self.player.radius + 4.0),
                vel: dir * speed,
                radius: if crit { 6.0 } else { 4.5 },
                damage,
                life: 1.35,
                color: if crit { Color::new(1.0, 0.96, 0.72, 1.0) } else { color },
                kind: BulletKind::Pulse,
                homing: false,
                crit,
            });
            self.particle(
                self.player.pos + dir * self.player.radius,
                dir * 80.0,
                color,
                0.22,
                2.2,
                1.0,
            );
        }

        if self.shoot_sfx_cd <= 0.0 {
            self.shoot_sfx_cd = 0.09;
            self.audio.play(&self.audio.shoot, 0.16);
        }
    }

    fn fire_missiles(&mut self, level: u32, evolved: bool) {
        let Some(target) = self.nearest_enemy(self.player.pos, 820.0) else {
            return;
        };
        let target_pos = self.enemies[target].pos;
        let base_angle = (target_pos - self.player.pos).y.atan2((target_pos - self.player.pos).x);
        let count = (1 + level / 3 + if evolved { 2 } else { 0 }) as usize;
        let base_damage = (18.0 + 8.0 * level as f32) * if evolved { 2.0 } else { 1.0 };
        let speed = 330.0 * self.player.stats.proj_speed;
        let color = WeaponKind::Missile.color();

        for i in 0..count {
            if self.bullets.len() >= BULLET_CAP {
                break;
            }
            let spread = (i as f32 - (count - 1) as f32 * 0.5) * 0.28;
            let angle = base_angle + spread + self.rng.range(-0.08, 0.08);
            let (damage, crit) = self.roll_damage(base_damage);
            let dir = vec2(angle.cos(), angle.sin());
            self.bullets.push(Bullet {
                pos: self.player.pos + dir * (self.player.radius + 6.0),
                vel: dir * speed,
                radius: 7.0,
                damage,
                life: 3.2,
                color,
                kind: BulletKind::Missile,
                homing: true,
                crit,
            });
        }
        self.audio.play(&self.audio.shoot, 0.14);
    }

    fn fire_nova(&mut self, level: u32, evolved: bool) {
        let radius = (85.0 + 14.0 * level as f32)
            * self.player.stats.area
            * if evolved { 1.5 } else { 1.0 };
        let base_damage = (14.0 + 7.0 * level as f32) * if evolved { 2.0 } else { 1.0 };
        let (damage, _) = self.roll_damage(base_damage);
        self.aoe_damage(self.player.pos, radius, damage, 0.0);
        for _ in 0..26 {
            let angle = self.rng.range(0.0, TAU);
            let dir = vec2(angle.cos(), angle.sin());
            let offset = self.rng.range(0.0, radius * 0.6);
            let speed = self.rng.range(120.0, 380.0);
            let life = self.rng.range(0.25, 0.65);
            let size = self.rng.range(2.0, 5.0);
            let color = if evolved {
                Color::new(1.0, 0.85, 0.5, 1.0)
            } else {
                WeaponKind::Nova.color()
            };
            self.particle(
                self.player.pos + dir * offset,
                dir * speed,
                color,
                life,
                size,
                2.0,
            );
        }
        self.shake = self.shake.max(7.0);
        self.audio.play(&self.audio.explode, 0.28);
    }

    fn fire_chain(&mut self, level: u32, evolved: bool) {
        let area = self.player.stats.area;
        let max_targets = (2 + level + if evolved { 2 } else { 0 }) as usize;
        let base_damage = (9.0 + 4.5 * level as f32) * if evolved { 1.8 } else { 1.0 };
        let mut hit: Vec<usize> = Vec::with_capacity(max_targets);
        let mut current = self.nearest_enemy(self.player.pos, 330.0 * area);
        let mut points = vec![self.player.pos];

        while let Some(index) = current {
            if hit.len() >= max_targets || hit.contains(&index) {
                break;
            }
            let enemy_pos = self.enemies[index].pos;
            let (damage, _) = self.roll_damage(base_damage);
            self.hurt_enemy(index, damage, false, 0.15);
            points.push(enemy_pos);
            hit.push(index);
            current = self.nearest_unhit(enemy_pos, 205.0 * area, &hit);
        }

        if points.len() > 1 {
            if self.lightnings.len() < LIGHTNING_CAP {
                self.lightnings.push(Lightning {
                    points: points.clone(),
                    life: 0.24,
                    max_life: 0.24,
                    color: WeaponKind::Chain.color(),
                });
            }
            for point in points.iter().skip(1) {
                for _ in 0..3 {
                    let velocity = self.rng.unit_vec() * self.rng.range(20.0, 130.0);
                    let life = self.rng.range(0.15, 0.35);
                    let size = self.rng.range(1.0, 3.0);
                    self.particle(
                        *point,
                        velocity,
                        WeaponKind::Chain.color(),
                        life,
                        size,
                        2.0,
                    );
                }
            }
            self.audio.play(&self.audio.hit, 0.2);
        }
    }

    fn fire_singularity(&mut self, level: u32, evolved: bool) {
        if self.black_holes.len() >= HOLE_CAP {
            return;
        }
        let pos = if let Some(index) = self.nearest_enemy(self.player.pos, 900.0) {
            self.enemies[index].pos
        } else {
            self.player.pos
                + vec2(self.player.facing.cos(), self.player.facing.sin()) * 220.0
        };
        let radius = (90.0 + 12.0 * level as f32)
            * self.player.stats.area
            * if evolved { 1.3 } else { 1.0 };
        let dps = (9.0 + 4.0 * level as f32) * self.player.stats.damage * if evolved { 2.0 } else { 1.0 };
        self.black_holes.push(BlackHole {
            pos,
            life: 3.0 + level as f32 * 0.2,
            max_life: 3.0 + level as f32 * 0.2,
            radius,
            dps,
            tick: 0.0,
        });
        self.audio.play(&self.audio.boss, 0.22);
        self.shake = self.shake.max(5.0);
    }

    fn update_orbit(&mut self, dt: f32) {
        let Some(weapon) = self
            .player
            .weapons
            .iter()
            .find(|weapon| weapon.kind == WeaponKind::Orbit)
            .copied()
        else {
            return;
        };
        let level = weapon.level;
        let evolved = weapon.evolved;
        let count = (1 + level / 2 + if evolved { 2 } else { 0 }) as usize;
        let radius = 62.0 + level as f32 * 7.0;
        let damage_base = (7.0 + 3.5 * level as f32) * if evolved { 1.8 } else { 1.0 };
        self.player.orbit_angle += dt * (2.1 + level as f32 * 0.15);

        for i in 0..count {
            let angle = self.player.orbit_angle + i as f32 * TAU / count as f32;
            let shard = self.player.pos + vec2(angle.cos(), angle.sin()) * radius;
            for index in 0..self.enemies.len() {
                let enemy = &self.enemies[index];
                if enemy.dead || enemy.orbit_cd > 0.0 {
                    continue;
                }
                if (enemy.pos - shard).length_squared() < (enemy.radius + 17.0).powi(2) {
                    let (damage, crit) = self.roll_damage(damage_base);
                    self.hurt_enemy(index, damage, crit, 0.45);
                    if index < self.enemies.len() {
                        self.enemies[index].orbit_cd = 0.34;
                    }
                    for _ in 0..2 {
                        let velocity = self.rng.unit_vec() * self.rng.range(20.0, 100.0);
                        self.particle(
                            shard,
                            velocity,
                            WeaponKind::Orbit.color(),
                            0.25,
                            2.0,
                            2.0,
                        );
                    }
                }
            }
        }
    }

    fn update_aura(&mut self, dt: f32) {
        let Some(weapon) = self
            .player
            .weapons
            .iter()
            .find(|weapon| weapon.kind == WeaponKind::Aura)
            .copied()
        else {
            return;
        };
        let level = weapon.level;
        let evolved = weapon.evolved;
        let radius = (85.0 + 10.0 * level as f32)
            * self.player.stats.area
            * if evolved { 1.4 } else { 1.0 };
        self.player.aura_timer -= dt * self.player.stats.attack_speed;
        if self.player.aura_timer > 0.0 {
            return;
        }
        self.player.aura_timer = 0.45;
        let tick_damage = (7.0 + 3.0 * level as f32)
            * self.player.stats.damage
            * if evolved { 1.8 } else { 1.0 }
            * 0.45;
        for index in 0..self.enemies.len() {
            let enemy = &self.enemies[index];
            if enemy.dead || enemy.aura_cd > 0.0 {
                continue;
            }
            if (enemy.pos - self.player.pos).length_squared() < (radius + enemy.radius).powi(2) {
                self.hurt_enemy(index, tick_damage, false, 0.55);
                if index < self.enemies.len() {
                    self.enemies[index].aura_cd = 0.4;
                }
            }
        }
    }

    fn nearest_unhit(&self, pos: Vec2, max_distance: f32, excluded: &[usize]) -> Option<usize> {
        let mut best = None;
        let mut best_distance = max_distance * max_distance;
        for (index, enemy) in self.enemies.iter().enumerate() {
            if enemy.dead || excluded.contains(&index) {
                continue;
            }
            let distance = (enemy.pos - pos).length_squared();
            if distance < best_distance {
                best_distance = distance;
                best = Some(index);
            }
        }
        best
    }

    fn roll_damage(&mut self, base: f32) -> (f32, bool) {
        let crit = self.rng.chance(self.player.stats.crit);
        let multiplier = if crit { self.player.stats.crit_mult } else { 1.0 };
        (base * self.player.stats.damage * multiplier, crit)
    }

    fn hurt_enemy(&mut self, index: usize, damage: f32, crit: bool, slow: f32) {
        if index >= self.enemies.len() || self.enemies[index].dead {
            return;
        }
        let (pos, killed) = {
            let enemy = &mut self.enemies[index];
            enemy.hp -= damage;
            enemy.hit_flash = 0.09;
            if slow > 0.0 {
                enemy.slow = enemy.slow.max(slow);
            }
            (enemy.pos, enemy.hp <= 0.0)
        };
        if self.player.stats.lifesteal > 0.0 {
            let heal = damage * self.player.stats.lifesteal;
            self.player.hp = (self.player.hp + heal).min(self.player.max_hp);
        }
        if crit && self.texts.len() < TEXT_CAP {
            self.add_text(pos, format!("{}", damage.round() as i32), Color::new(1.0, 0.92, 0.62, 1.0), 18.0);
        }
        if self.hit_sfx_cd <= 0.0 {
            self.hit_sfx_cd = 0.05;
            self.audio.play(&self.audio.hit, 0.12);
        }
        if killed {
            self.kill_enemy(index);
        }
    }

    fn kill_enemy(&mut self, index: usize) {
        if index >= self.enemies.len() || self.enemies[index].dead {
            return;
        }
        let enemy = self.enemies[index].clone();
        self.enemies[index].dead = true;
        self.kills += 1;
        self.essence += (enemy.xp * 0.35) as u32 + 1;
        self.add_mass(enemy.mass * 0.35);

        let color = match enemy.kind {
            EnemyKind::Drifter => Color::new(0.84, 0.48, 1.0, 1.0),
            EnemyKind::Swarm => Color::new(1.0, 0.52, 0.48, 1.0),
            EnemyKind::Shooter => Color::new(1.0, 0.72, 0.34, 1.0),
            EnemyKind::Brute => Color::new(1.0, 0.34, 0.40, 1.0),
            EnemyKind::Splitter => Color::new(0.52, 1.0, 0.62, 1.0),
            EnemyKind::Boss => Color::new(1.0, 0.42, 0.62, 1.0),
        };
        self.burst(enemy.pos, color, if enemy.kind == EnemyKind::Boss { 60 } else { 10 }, 220.0, 3.2);

        let xp_orbs = if enemy.kind == EnemyKind::Boss {
            14
        } else if enemy.elite {
            4
        } else {
            2
        };
        for _ in 0..xp_orbs {
            if self.pickups.len() >= PICKUP_CAP {
                break;
            }
            let offset = self.rng.unit_vec() * self.rng.range(0.0, enemy.radius);
            let pos = enemy.pos + offset;
            self.spawn_pickup(PickupKind::Xp, pos, enemy.xp / xp_orbs as f32);
        }
        let motes = if enemy.kind == EnemyKind::Boss { 8 } else { 2 };
        for _ in 0..motes {
            if self.pickups.len() >= PICKUP_CAP {
                break;
            }
            let offset = self.rng.unit_vec() * self.rng.range(0.0, enemy.radius);
            let pos = enemy.pos + offset;
            self.spawn_pickup(PickupKind::Mass, pos, enemy.mass * 0.35 / motes as f32);
        }
        if self.rng.chance(0.035) && self.pickups.len() < PICKUP_CAP {
            self.spawn_pickup(PickupKind::Heal, enemy.pos, 26.0);
        }

        if enemy.kind == EnemyKind::Splitter && !enemy.dead {
            for _ in 0..2 {
                if self.enemies.len() >= ENEMY_CAP {
                    break;
                }
                let split = Enemy {
                    kind: EnemyKind::Swarm,
                    pos: enemy.pos + self.rng.unit_vec() * 12.0,
                    vel: self.rng.unit_vec() * 60.0,
                    hp: 7.0,
                    max_hp: 7.0,
                    radius: 8.0,
                    damage: 5.0,
                    speed: 92.0,
                    mass: 1.5,
                    xp: 1.5,
                    hit_flash: 0.0,
                    slow: 0.0,
                    orbit_cd: 0.0,
                    aura_cd: 0.0,
                    sing_cd: 0.0,
                    shoot_cd: 0.0,
                    summon_cd: 0.0,
                    seed: self.rng.range(0.0, TAU),
                    elite: false,
                    dead: false,
                };
                self.enemies.push(split);
            }
        }

        if self.player.path == Some(Path::War) && self.rng.chance(0.14) {
            self.pending_aoe.push(PendingAoe {
                pos: enemy.pos,
                radius: 70.0,
                damage: 16.0 + self.player.level as f32 * 2.4,
                slow: 0.0,
            });
        }
        if self.player.path == Some(Path::Bio) {
            self.player.hp = (self.player.hp + 1.2).min(self.player.max_hp);
        }

        if enemy.kind == EnemyKind::Boss {
            self.banner = Some(("BOSS DIHANCURKAN".to_owned(), 2.8));
            self.shake = self.shake.max(20.0);
            self.audio.play(&self.audio.explode, 0.8);
            self.audio.play(&self.audio.evolve, 0.5);
        } else {
            self.audio.play(&self.audio.explode, if enemy.elite { 0.38 } else { 0.16 });
        }
    }

    fn aoe_damage(&mut self, pos: Vec2, radius: f32, damage: f32, slow: f32) {
        for index in 0..self.enemies.len() {
            let enemy = &self.enemies[index];
            if enemy.dead {
                continue;
            }
            if (enemy.pos - pos).length_squared() < (radius + enemy.radius).powi(2) {
                self.hurt_enemy(index, damage, false, slow);
            }
        }
    }

    fn process_pending_aoe(&mut self) {
        let mut guard = 0;
        while let Some(aoe) = self.pending_aoe.pop() {
            self.aoe_damage(aoe.pos, aoe.radius, aoe.damage, aoe.slow);
            guard += 1;
            if guard > 32 {
                self.pending_aoe.clear();
                break;
            }
        }
    }

    fn spawn_pickup(&mut self, kind: PickupKind, pos: Vec2, value: f32) {
        if self.pickups.len() >= PICKUP_CAP {
            return;
        }
        self.pickups.push(Pickup {
            kind,
            pos,
            vel: self.rng.unit_vec() * self.rng.range(20.0, 90.0),
            value,
            life: 28.0,
            seed: self.rng.range(0.0, TAU),
        });
    }
}

impl Game {
    fn update_enemies(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let player_radius = self.player.radius;
        let player_path = self.player.path;
        let mut contact_damage: f32 = 0.0;
        let mut shots: Vec<EnemyBullet> = Vec::new();
        let mut summons: Vec<Vec2> = Vec::new();

        for index in 0..self.enemies.len() {
            let enemy = &mut self.enemies[index];
            if enemy.dead {
                continue;
            }
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
            enemy.slow = (enemy.slow - dt).max(0.0);
            enemy.orbit_cd = (enemy.orbit_cd - dt).max(0.0);
            enemy.aura_cd = (enemy.aura_cd - dt).max(0.0);
            enemy.sing_cd = (enemy.sing_cd - dt).max(0.0);
            enemy.shoot_cd -= dt;

            let to_player = player_pos - enemy.pos;
            let distance = to_player.length().max(0.001);
            let direction = to_player / distance;
            let mut slow_multiplier = if enemy.slow > 0.0 { 0.62 } else { 1.0 };
            if player_path == Some(Path::Cryo) && distance < 250.0 {
                slow_multiplier *= 0.86;
                enemy.slow = enemy.slow.max(0.12);
            }

            match enemy.kind {
                EnemyKind::Drifter => {
                    let wobble = vec2(
                        (enemy.seed + self.time * 2.2).cos(),
                        (enemy.seed + self.time * 2.2).sin(),
                    ) * 18.0;
                    enemy.vel = direction * enemy.speed * slow_multiplier + wobble;
                }
                EnemyKind::Swarm => {
                    enemy.vel = direction * enemy.speed * slow_multiplier;
                }
                EnemyKind::Shooter => {
                    let strafe = vec2(-direction.y, direction.x)
                        * (enemy.seed + self.time * 0.7).sin()
                        * enemy.speed
                        * 0.7;
                    if distance > 310.0 {
                        enemy.vel = direction * enemy.speed * slow_multiplier + strafe;
                    } else if distance < 190.0 {
                        enemy.vel = -direction * enemy.speed * 0.8 * slow_multiplier + strafe;
                    } else {
                        enemy.vel = strafe * slow_multiplier;
                    }
                    if enemy.shoot_cd <= 0.0 && distance < 520.0 {
                        enemy.shoot_cd = 2.3;
                        let spread = (enemy.seed + self.time * 1.3).sin() * 0.09;
                        let angle = direction.y.atan2(direction.x) + spread;
                        let dir = vec2(angle.cos(), angle.sin());
                        shots.push(EnemyBullet {
                            pos: enemy.pos + dir * (enemy.radius + 3.0),
                            vel: dir * 205.0
                                * (0.9 + self.run_time * 0.0015).min(1.6),
                            radius: 5.0,
                            damage: enemy.damage * 0.9,
                            life: 4.0,
                            color: Color::new(1.0, 0.66, 0.32, 1.0),
                        });
                    }
                }
                EnemyKind::Brute => {
                    enemy.vel = direction * enemy.speed * slow_multiplier;
                }
                EnemyKind::Splitter => {
                    let pulse = 1.0 + (self.time * 3.0 + enemy.seed).sin() * 0.18;
                    enemy.vel = direction * enemy.speed * pulse * slow_multiplier;
                }
                EnemyKind::Boss => {
                    let enrage = if enemy.hp < enemy.max_hp * 0.5 { 1.35 } else { 1.0 };
                    enemy.vel = direction * enemy.speed * enrage * slow_multiplier;
                    enemy.summon_cd -= dt;
                    if enemy.summon_cd <= 0.0 {
                        enemy.summon_cd = 9.0;
                        summons.push(enemy.pos);
                    }
                    if enemy.shoot_cd <= 0.0 {
                        enemy.shoot_cd = if enrage > 1.0 { 2.1 } else { 2.9 };
                        let count = 14;
                        let offset = self.time * 0.8;
                        for i in 0..count {
                            let angle = offset + i as f32 * TAU / count as f32;
                            let dir = vec2(angle.cos(), angle.sin());
                            shots.push(EnemyBullet {
                                pos: enemy.pos + dir * (enemy.radius + 6.0),
                                vel: dir * 150.0,
                                radius: 6.0,
                                damage: enemy.damage * 0.55,
                                life: 5.0,
                                color: Color::new(1.0, 0.36, 0.6, 1.0),
                            });
                        }
                    }
                }
            }

            enemy.pos += enemy.vel * dt;
            if distance < enemy.radius + player_radius {
                contact_damage = contact_damage.max(enemy.damage);
                enemy.pos -= direction * 12.0;
                enemy.vel = -direction * 90.0;
            }
        }

        // Boss reinforcements: three swarm units spawn in a ring around the boss.
        for origin in summons {
            for i in 0..3 {
                if self.enemies.len() >= ENEMY_CAP {
                    break;
                }
                let angle = i as f32 * TAU / 3.0 + self.time;
                let direction = vec2(angle.cos(), angle.sin());
                self.enemies.push(Enemy {
                    kind: EnemyKind::Swarm,
                    pos: origin + direction * 58.0,
                    vel: direction * 90.0,
                    hp: 8.0 + self.run_time * 0.05,
                    max_hp: 8.0 + self.run_time * 0.05,
                    radius: 8.0,
                    damage: 5.0 + self.run_time * 0.01,
                    speed: 96.0,
                    mass: 1.5,
                    xp: 1.5,
                    hit_flash: 0.0,
                    slow: 0.0,
                    orbit_cd: 0.0,
                    aura_cd: 0.0,
                    sing_cd: 0.0,
                    shoot_cd: 0.0,
                    summon_cd: 0.0,
                    seed: self.rng.range(0.0, TAU),
                    elite: false,
                    dead: false,
                });
            }
            self.burst(origin, Color::new(1.0, 0.32, 0.56, 1.0), 14, 170.0, 2.8);
        }

        // Soft separation keeps the swarm readable without a spatial hash.
        let count = self.enemies.len();
        for i in 0..count {
            for j in (i + 1)..count {
                let (left, right) = self.enemies.split_at_mut(j);
                let a = &mut left[i];
                let b = &mut right[0];
                if a.dead || b.dead {
                    continue;
                }
                let delta = b.pos - a.pos;
                let distance_sq = delta.length_squared();
                let min_distance = a.radius + b.radius;
                if distance_sq < min_distance * min_distance && distance_sq > 0.0001 {
                    let distance = distance_sq.sqrt();
                    let push = (min_distance - distance) * 0.5;
                    let normal = delta / distance;
                    a.pos -= normal * push;
                    b.pos += normal * push;
                }
            }
        }

        for shot in shots {
            if self.enemy_bullets.len() < ENEMY_BULLET_CAP {
                self.enemy_bullets.push(shot);
            }
        }
        if contact_damage > 0.0 {
            self.hurt_player(contact_damage);
        }

        // Recycle dead slots so the enemy cap stays available during long runs.
        self.enemies.retain(|enemy| !enemy.dead);
    }

    fn update_bullets(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        for index in 0..self.bullets.len() {
            let target_pos = if self.bullets[index].homing && self.bullets[index].life > 0.0 {
                self.nearest_enemy(self.bullets[index].pos, 460.0)
                    .map(|target| self.enemies[target].pos)
            } else {
                None
            };
            let bullet = &mut self.bullets[index];
            if bullet.life <= 0.0 {
                continue;
            }
            if let Some(target_pos) = target_pos {
                let desired = (target_pos - bullet.pos).y.atan2((target_pos - bullet.pos).x);
                let current = bullet.vel.y.atan2(bullet.vel.x);
                let mut difference = desired - current;
                while difference > std::f32::consts::PI {
                    difference -= TAU;
                }
                while difference < -std::f32::consts::PI {
                    difference += TAU;
                }
                let turn = difference.clamp(-3.6 * dt, 3.6 * dt);
                let angle = current + turn;
                let speed = bullet.vel.length();
                bullet.vel = vec2(angle.cos(), angle.sin()) * speed;
            }
            bullet.pos += bullet.vel * dt;
            bullet.life -= dt;
            if (bullet.pos - player_pos).length_squared() > 2_400.0 * 2_400.0 {
                bullet.life = 0.0;
            }
        }

        for index in 0..self.bullets.len() {
            if self.bullets[index].life <= 0.0 {
                continue;
            }
            let bullet_pos = self.bullets[index].pos;
            let bullet_radius = self.bullets[index].radius;
            let mut hit: Option<usize> = None;
            for (enemy_index, enemy) in self.enemies.iter().enumerate() {
                if enemy.dead {
                    continue;
                }
                if (enemy.pos - bullet_pos).length_squared()
                    < (enemy.radius + bullet_radius).powi(2)
                {
                    hit = Some(enemy_index);
                    break;
                }
            }
            if let Some(enemy_index) = hit {
                let damage = self.bullets[index].damage;
                let crit = self.bullets[index].crit;
                let kind = self.bullets[index].kind;
                let color = self.bullets[index].color;
                self.hurt_enemy(enemy_index, damage, crit, 0.0);
                self.bullets[index].life = 0.0;
                if kind == BulletKind::Missile {
                    self.aoe_damage(bullet_pos, 52.0, damage * 0.45, 0.0);
                    for _ in 0..8 {
                        let velocity = self.rng.unit_vec() * self.rng.range(40.0, 180.0);
                        let life = self.rng.range(0.2, 0.45);
                        let size = self.rng.range(1.5, 4.0);
                        self.particle(
                            bullet_pos,
                            velocity,
                            color,
                            life,
                            size,
                            2.5,
                        );
                    }
                }
            } else if self.rng.chance(0.25) {
                self.particle(
                    bullet_pos,
                    Vec2::ZERO,
                    self.bullets[index].color,
                    0.18,
                    1.8,
                    1.0,
                );
            }
        }
        self.bullets.retain(|bullet| bullet.life > 0.0);
    }

    fn update_enemy_bullets(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let player_radius = self.player.radius;
        let mut index = 0;
        while index < self.enemy_bullets.len() {
            let (hit, expired, damage) = {
                let bullet = &mut self.enemy_bullets[index];
                bullet.pos += bullet.vel * dt;
                bullet.life -= dt;
                let hit = (bullet.pos - player_pos).length_squared()
                    < (bullet.radius + player_radius).powi(2);
                let expired = bullet.life <= 0.0
                    || (bullet.pos - player_pos).length_squared() > 2_600.0 * 2_600.0;
                (hit, expired, bullet.damage)
            };
            if hit {
                self.enemy_bullets.remove(index);
                self.hurt_player(damage);
            } else if expired {
                self.enemy_bullets.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let player_radius = self.player.radius;
        let pickup_radius = self.player.stats.pickup;
        let mut index = 0;
        while index < self.pickups.len() {
            let (collect, expired) = {
                let pickup = &mut self.pickups[index];
                pickup.life -= dt;
                let to_player = player_pos - pickup.pos;
                let distance = to_player.length().max(0.001);
                if distance < pickup_radius {
                    let pull = (1.0 - distance / pickup_radius).clamp(0.0, 1.0);
                    pickup.vel += (to_player / distance) * (220.0 + 680.0 * pull) * dt;
                }
                pickup.vel *= (1.0 - 2.2 * dt).max(0.0);
                pickup.pos += pickup.vel * dt;
                (
                    distance < player_radius + 11.0,
                    pickup.life <= 0.0,
                )
            };
            if collect {
                let pickup = self.pickups.remove(index);
                self.apply_pickup(pickup);
            } else if expired {
                self.pickups.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn apply_pickup(&mut self, pickup: Pickup) {
        match pickup.kind {
            PickupKind::Xp => {
                self.gain_xp(pickup.value);
                self.audio.play(&self.audio.pickup, 0.14);
            }
            PickupKind::Mass => {
                self.add_mass(pickup.value);
                self.audio.play(&self.audio.pickup, 0.10);
            }
            PickupKind::Heal => {
                self.player.hp = (self.player.hp + pickup.value).min(self.player.max_hp);
                self.audio.play(&self.audio.pickup, 0.24);
            }
        }
        let color = match pickup.kind {
            PickupKind::Xp => Color::new(0.52, 0.94, 1.0, 1.0),
            PickupKind::Mass => Color::new(1.0, 0.78, 0.42, 1.0),
            PickupKind::Heal => Color::new(0.48, 1.0, 0.64, 1.0),
        };
        for _ in 0..4 {
            let velocity = self.rng.unit_vec() * self.rng.range(20.0, 100.0);
            self.particle(
                pickup.pos,
                velocity,
                color,
                0.3,
                2.0,
                2.0,
            );
        }
    }

    fn update_black_holes(&mut self, dt: f32) {
        let mut index = 0;
        while index < self.black_holes.len() {
            let (expired, hole_pos, radius, dps) = {
                let hole = &mut self.black_holes[index];
                hole.life -= dt;
                hole.tick -= dt;
                (hole.life <= 0.0, hole.pos, hole.radius, hole.dps)
            };
            if expired {
                self.black_holes.remove(index);
            } else {
                index += 1;
            }

            for enemy_index in 0..self.enemies.len() {
                let (dead, enemy_pos) = {
                    let enemy = &mut self.enemies[enemy_index];
                    if enemy.dead {
                        continue;
                    }
                    let delta = hole_pos - enemy.pos;
                    let distance = delta.length().max(1.0);
                    if distance < radius * 2.6 {
                        let pull = (1.0 - distance / (radius * 2.6)).max(0.0);
                        enemy.pos += (delta / distance) * (220.0 * pull) * dt;
                    }
                    let mut dead = false;
                    if distance < radius + enemy.radius && enemy.sing_cd <= 0.0 {
                        enemy.sing_cd = 0.35;
                        enemy.hp -= dps * 0.35;
                        enemy.hit_flash = 0.08;
                        dead = enemy.hp <= 0.0;
                    }
                    (dead, enemy.pos)
                };
                if dead {
                    self.kill_enemy(enemy_index);
                }
                if self.rng.chance(0.5) {
                    let velocity = self.rng.unit_vec() * self.rng.range(20.0, 90.0);
                    self.particle(
                        enemy_pos,
                        velocity,
                        Color::new(0.72, 0.42, 1.0, 1.0),
                        0.3,
                        2.0,
                        2.0,
                    );
                }
            }

            if self.rng.chance(0.7) {
                let angle = self.rng.range(0.0, TAU);
                let distance = self.rng.range(radius * 0.2, radius * 1.2);
                self.particle(
                    hole_pos + vec2(angle.cos(), angle.sin()) * distance,
                    vec2(-angle.sin(), angle.cos()) * 90.0,
                    Color::new(0.78, 0.44, 1.0, 1.0),
                    0.35,
                    2.2,
                    1.0,
                );
            }
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for particle in &mut self.particles {
            particle.life -= dt;
            particle.pos += particle.vel * dt;
            particle.vel *= (1.0 - particle.drag * dt).max(0.0);
        }
        self.particles.retain(|particle| particle.life > 0.0);

        for text in &mut self.texts {
            text.life -= dt;
            text.pos += text.vel * dt;
            text.vel.y -= 26.0 * dt;
        }
        self.texts.retain(|text| text.life > 0.0);

        for lightning in &mut self.lightnings {
            lightning.life -= dt;
        }
        self.lightnings.retain(|lightning| lightning.life > 0.0);
    }

    fn particle(
        &mut self,
        pos: Vec2,
        vel: Vec2,
        color: Color,
        life: f32,
        size: f32,
        drag: f32,
    ) {
        let particle = Particle {
            pos,
            vel,
            life,
            max_life: life,
            size,
            color,
            drag,
        };
        if self.particles.len() < PARTICLE_CAP {
            self.particles.push(particle);
        } else if !self.particles.is_empty() {
            let index = self.rng.usize(self.particles.len());
            self.particles[index] = particle;
        }
    }

    fn burst(&mut self, pos: Vec2, color: Color, count: usize, speed: f32, size: f32) {
        for _ in 0..count {
            let velocity = self.rng.unit_vec() * self.rng.range(speed * 0.2, speed);
            let life = self.rng.range(0.25, 0.75);
            let particle_size = self.rng.range(size * 0.5, size);
            self.particle(pos, velocity, color, life, particle_size, 2.2);
        }
    }

    fn add_text(&mut self, pos: Vec2, text: String, color: Color, size: f32) {
        if self.texts.len() >= TEXT_CAP {
            return;
        }
        self.texts.push(FloatingText {
            pos,
            vel: vec2(0.0, -34.0),
            life: 0.75,
            max_life: 0.75,
            text,
            color,
            size,
        });
    }
}

impl Game {
    fn generate_choices(&mut self) -> Vec<Upgrade> {
        let mut pool: Vec<Upgrade> = Vec::with_capacity(32);
        {
            let player = &self.player;
            for weapon in &player.weapons {
                if weapon.level >= weapon.kind.max_level()
                    && !weapon.evolved
                    && player.stage.index() >= Stage::Star.index()
                {
                    pool.push(Upgrade {
                        kind: UpgradeKind::EvolveWeapon(weapon.kind),
                        title: format!("EVOLUSI: {}", weapon.kind.evolved_name()),
                        description: format!(
                            "Ubah {} menjadi bentuk ultimate. Damage dan area naik drastis.",
                            weapon.kind.name()
                        ),
                        color: weapon.kind.color(),
                        tag: "EVOLUSI",
                        weight: 115.0,
                    });
                }
            }

            if player.weapons.len() < 4 {
                for kind in WeaponKind::ALL {
                    let owned = player.weapons.iter().any(|weapon| weapon.kind == kind);
                    if !owned && player.stage.index() >= kind.unlock_stage().index() {
                        pool.push(Upgrade {
                            kind: UpgradeKind::NewWeapon(kind),
                            title: kind.name().to_owned(),
                            description: format!("Senjata baru. {}", kind.description()),
                            color: kind.color(),
                            tag: "SENJATA BARU",
                            weight: 62.0,
                        });
                    }
                }
            }

            for weapon in &player.weapons {
                if weapon.level < weapon.kind.max_level() {
                    pool.push(Upgrade {
                        kind: UpgradeKind::LevelWeapon(weapon.kind),
                        title: format!("{} Lv.{}", weapon.display_name(), weapon.level + 1),
                        description: format!(
                            "Tingkatkan {}. Damage, jumlah proyektil, dan area bertambah.",
                            weapon.kind.name()
                        ),
                        color: weapon.kind.color(),
                        tag: "UPGRADE",
                        weight: 58.0,
                    });
                }
            }

            if let Some(path) = player.path {
                if !player.path_mastery && player.stage.index() >= Stage::Star.index() {
                    let (title, description) = match path {
                        Path::Cryo => (
                            "MASTERY: Inti Beku",
                            "Musuh di sekitar melambat lebih kuat. Armor +5, slow +20%.",
                        ),
                        Path::Bio => (
                            "MASTERY: Jantung Galaksi",
                            "Regenerasi +2 hull/detik dan lifesteal +2%.",
                        ),
                        Path::War => (
                            "MASTERY: Mata Perang",
                            "Damage +25% dan crit +8%. Tidak ada yang tersisa.",
                        ),
                    };
                    pool.push(Upgrade {
                        kind: UpgradeKind::PathMastery,
                        title: title.to_owned(),
                        description: description.to_owned(),
                        color: path.color(),
                        tag: "JALUR",
                        weight: 95.0,
                    });
                }
            }

            for passive in Passive::ALL {
                pool.push(Upgrade {
                    kind: UpgradeKind::Passive(passive),
                    title: passive.title().to_owned(),
                    description: passive.description().to_owned(),
                    color: passive.color(),
                    tag: "MUTASI",
                    weight: 25.0,
                });
            }

            if player.hp < player.max_hp * 0.55 {
                pool.push(Upgrade {
                    kind: UpgradeKind::Heal,
                    title: "Reparasi Darurat".to_owned(),
                    description: "Pulihkan 45% max hull saat ini juga.".to_owned(),
                    color: Color::new(0.52, 1.0, 0.66, 1.0),
                    tag: "PULIH",
                    weight: 34.0,
                });
            }
        }

        let mut picked = Vec::with_capacity(3);
        while picked.len() < 3 && !pool.is_empty() {
            let total: f32 = pool.iter().map(|upgrade| upgrade.weight.max(0.1)).sum();
            let mut roll = self.rng.range(0.0, total);
            let mut selected = pool.len() - 1;
            for (index, upgrade) in pool.iter().enumerate() {
                let weight = upgrade.weight.max(0.1);
                if roll <= weight {
                    selected = index;
                    break;
                }
                roll -= weight;
            }
            picked.push(pool.remove(selected));
        }
        picked
    }

    fn apply_upgrade(&mut self, upgrade: &Upgrade) {
        match upgrade.kind {
            UpgradeKind::NewWeapon(kind) => {
                if self.player.weapons.len() < 4
                    && !self.player.weapons.iter().any(|weapon| weapon.kind == kind)
                {
                    self.player.weapons.push(Weapon::new(kind));
                }
            }
            UpgradeKind::LevelWeapon(kind) => {
                if let Some(weapon) = self
                    .player
                    .weapons
                    .iter_mut()
                    .find(|weapon| weapon.kind == kind)
                {
                    weapon.level = (weapon.level + 1).min(kind.max_level());
                }
            }
            UpgradeKind::EvolveWeapon(kind) => {
                if let Some(weapon) = self
                    .player
                    .weapons
                    .iter_mut()
                    .find(|weapon| weapon.kind == kind)
                {
                    weapon.evolved = true;
                }
                self.banner = Some((format!("EVOLUSI: {}", kind.evolved_name().to_uppercase()), 2.8));
                self.shake = self.shake.max(9.0);
            }
            UpgradeKind::Passive(passive) => self.apply_passive(passive),
            UpgradeKind::PathMastery => {
                self.player.path_mastery = true;
                match self.player.path {
                    Some(Path::Cryo) => {
                        self.player.stats.armor += 5.0;
                        self.player.stats.slow_power += 0.20;
                    }
                    Some(Path::Bio) => {
                        self.player.stats.regen += 2.0;
                        self.player.stats.lifesteal += 0.02;
                    }
                    Some(Path::War) => {
                        self.player.stats.damage += 0.25;
                        self.player.stats.crit += 0.08;
                    }
                    None => {}
                }
            }
            UpgradeKind::Heal => {
                let heal = self.player.max_hp * 0.45;
                self.player.hp = (self.player.hp + heal).min(self.player.max_hp);
            }
        }

        self.player.hp = self.player.hp.min(self.player.max_hp);
        self.flash = 0.28;
        self.flash_color = upgrade.color;
        self.burst(self.player.pos, upgrade.color, 26, 240.0, 3.4);
        self.audio.play(&self.audio.levelup, 0.5);
    }

    fn apply_passive(&mut self, passive: Passive) {
        let mut stats = self.player.stats;
        match passive {
            Passive::Damage => stats.damage += 0.12,
            Passive::AttackSpeed => stats.attack_speed += 0.10,
            Passive::MoveSpeed => stats.move_speed += 18.0,
            Passive::MaxHp => {
                self.player.max_hp += 26.0;
                self.player.hp = (self.player.hp + 26.0).min(self.player.max_hp);
            }
            Passive::Pickup => stats.pickup += 30.0,
            Passive::Crit => stats.crit += 0.05,
            Passive::Armor => stats.armor += 3.0,
            Passive::Regen => stats.regen += 0.4,
            Passive::XpGain => stats.xp_gain += 0.15,
            Passive::MassGain => stats.mass_gain += 0.15,
            Passive::Area => stats.area += 0.10,
            Passive::ProjSpeed => stats.proj_speed += 0.12,
            Passive::Lifesteal => stats.lifesteal += 0.008,
        }
        self.player.stats = stats;
    }
}

fn weapon_cooldown(kind: WeaponKind, level: u32, evolved: bool) -> f32 {
    let base = match kind {
        WeaponKind::Pulse => (0.62 - 0.05 * level as f32).max(0.18),
        WeaponKind::Nova => (3.4 - 0.25 * level as f32).max(1.6),
        WeaponKind::Chain => (2.6 - 0.18 * level as f32).max(1.2),
        WeaponKind::Missile => (2.2 - 0.16 * level as f32).max(1.0),
        WeaponKind::Singularity => (9.5 - 0.7 * level as f32).max(5.0),
        WeaponKind::Orbit | WeaponKind::Aura => 1.0,
    };
    let multiplier = match kind {
        WeaponKind::Pulse => 0.56,
        WeaponKind::Nova => 0.65,
        WeaponKind::Chain => 0.66,
        WeaponKind::Missile => 0.60,
        WeaponKind::Singularity => 0.66,
        WeaponKind::Orbit | WeaponKind::Aura => 1.0,
    };
    if evolved {
        (base * multiplier).max(0.12)
    } else {
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_thresholds_are_monotonic() {
        for pair in Stage::ALL.windows(2) {
            assert!(pair[0].threshold() < pair[1].threshold());
        }
    }

    #[test]
    fn mass_maps_to_expected_stage() {
        assert_eq!(Stage::for_mass(0.0), Stage::Asteroid);
        assert_eq!(Stage::for_mass(54.9), Stage::Asteroid);
        assert_eq!(Stage::for_mass(55.0), Stage::Moon);
        assert_eq!(Stage::for_mass(179.9), Stage::Moon);
        assert_eq!(Stage::for_mass(180.0), Stage::Planet);
        assert_eq!(Stage::for_mass(520.0), Stage::Star);
        assert_eq!(Stage::for_mass(1_400.0), Stage::Giant);
        assert_eq!(Stage::for_mass(3_199.9), Stage::Giant);
        assert_eq!(Stage::for_mass(3_200.0), Stage::BlackHole);
        assert_eq!(Stage::for_mass(99_999.0), Stage::BlackHole);
    }

    #[test]
    fn next_chain_ends_at_black_hole() {
        let mut stage = Stage::Asteroid;
        for _ in 0..Stage::ALL.len() - 1 {
            stage = stage.next().expect("stage should advance");
        }
        assert_eq!(stage, Stage::BlackHole);
        assert!(stage.next().is_none());
    }

    #[test]
    fn body_radius_grows_but_stays_bounded() {
        let small = Player::body_radius(0.0);
        let growing = Player::body_radius(100.0);
        let large = Player::body_radius(400.0);
        let huge = Player::body_radius(1_000_000.0);
        assert!(small < growing);
        assert!(growing < large);
        assert!(large < huge);
        assert_eq!(huge, 29.0);
    }

    #[test]
    fn evolved_weapons_fire_faster() {
        for kind in [
            WeaponKind::Pulse,
            WeaponKind::Nova,
            WeaponKind::Chain,
            WeaponKind::Missile,
            WeaponKind::Singularity,
        ] {
            let normal = weapon_cooldown(kind, 5, false);
            let evolved = weapon_cooldown(kind, 5, true);
            assert!(evolved < normal, "{kind:?} should speed up when evolved");
            assert!(evolved >= 0.12);
        }
        assert_eq!(
            weapon_cooldown(WeaponKind::Orbit, 5, true),
            weapon_cooldown(WeaponKind::Orbit, 5, false)
        );
    }

    #[test]
    fn rng_is_deterministic_and_in_range() {
        use crate::rng::Rng;
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut rng = Rng::new(1234);
        for _ in 0..1_000 {
            let value = rng.range(-3.0, 5.0);
            assert!((-3.0..=5.0).contains(&value));
        }
    }
}
