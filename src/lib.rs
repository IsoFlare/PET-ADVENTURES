//! PET ADVENTURES: collectable companions for Starling / Sunrise.
//!
//! * Nine companions are drawn as small voxel creatures with `submit_custom_geometry`, so the mod
//!   needs no custom entities and no patches; they exist only on the player's own screen.
//! * They follow the player, animate, gain XP from exploring and unlock through discoveries.
//! * A six-page menu (collection, equipped, journal, settings, presets, about) and a rename field.
//! * Progress is saved as a small text file in the game's config folder.
//!
//! Everything that is not a game call lives in plain modules with unit tests.
mod anim;
mod config;
mod follow;
mod fx;
mod geom;
mod gui;
mod layout;
mod messages;
mod models;
mod previews;
mod progress;
mod raster;
mod rt;
mod save;
mod species;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use mod_api::client::widgets::TextField;
use mod_api::{
    self, ClientHost, ClientLevelUnloadEvent, ClientSetupContext, ClientSetupEvent, ClientStoppingEvent, ClientTickPostEvent, Hooks,
    KeyRegistration, ModKeyMappingRef, Registrar, RegistrationContext, RenderGuiPostEvent, ScreenInitPostEvent, SettingKey,
    SettingSpec, SettingValue, SubmitCustomGeometryEvent, Text,
};

use anim::Input;
use config::Cfg;
use geom::{Placement, Quad, Scratch};
use gui::Gui;
use models::Model;
use rt::{Ev, PlayerState, Runtime};
use species::{info, stage_progress, Rarity, Species, Stage};

const MOD_ID: &str = "pet_adventures";
const KEY_MENU: &str = "open_menu";
const KEY_PET: &str = "pet";
const KEY_TRICK: &str = "trick";
const CONFIG_VERSION: f64 = 1.0;

#[derive(Clone, Copy)]
struct Keys {
    enabled: SettingKey,
    follow: SettingKey,
    particles: SettingKey,
    quality: SettingKey,
    distance: SettingKey,
    scale: SettingKey,
    hud: SettingKey,
    perf: SettingKey,
    messages: SettingKey,
    nametag: SettingKey,
    config_version: SettingKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
static RT: OnceLock<Mutex<Runtime>> = OnceLock::new();
/// The settings as of the last tick, for hooks that run every frame.
static CFG: Mutex<Cfg> = Mutex::new(Cfg { enabled: true, follow: true, particles: true, quality: 1, distance: 2.5, scale: 1.0, hud: true, perf: false, messages: true, nametag: true });
static TOASTS: Mutex<Vec<Toast>> = Mutex::new(Vec::new());
static DRAW_WARNED: AtomicBool = AtomicBool::new(false);

struct Toast {
    sp: Species,
    born: Instant,
    secs: f32,
}

#[derive(Default)]
struct DrawBuf {
    scratch: Scratch,
    quads: Vec<Quad>,
    world: Vec<mod_api::WorldQuad>,
    fx: Vec<models::Part>,
    model: Option<(Species, Stage, Arc<Model>)>,
}

static DRAW: Mutex<Option<DrawBuf>> = Mutex::new(None);

pub fn rt() -> MutexGuard<'static, Runtime> {
    RT.get_or_init(|| Mutex::new(Runtime::default())).lock().unwrap_or_else(|e| e.into_inner())
}

fn cached_cfg() -> Cfg {
    *CFG.lock().unwrap_or_else(|e| e.into_inner())
}

fn lock_toasts() -> MutexGuard<'static, Vec<Toast>> {
    TOASTS.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn read_cfg(host: &dyn ClientHost) -> Cfg {
    let Some(k) = KEYS.get() else { return Cfg::default() };
    let d = Cfg::default();
    Cfg {
        enabled: host.setting_bool(k.enabled).unwrap_or(d.enabled),
        follow: host.setting_bool(k.follow).unwrap_or(d.follow),
        particles: host.setting_bool(k.particles).unwrap_or(d.particles),
        quality: host.setting_choice(k.quality).map(|v| v as usize).unwrap_or(d.quality),
        distance: host.setting_f64(k.distance).map(|v| v as f32).unwrap_or(d.distance),
        scale: host.setting_f64(k.scale).map(|v| v as f32).unwrap_or(d.scale),
        hud: host.setting_bool(k.hud).unwrap_or(d.hud),
        perf: host.setting_bool(k.perf).unwrap_or(d.perf),
        messages: host.setting_bool(k.messages).unwrap_or(d.messages),
        nametag: host.setting_bool(k.nametag).unwrap_or(d.nametag),
    }
    .sanitized()
}

pub fn write_cfg(host: &mut dyn ClientHost, c: &Cfg) {
    let Some(k) = KEYS.get().copied() else { return };
    let c = c.sanitized();
    let old = read_cfg(host);
    let mut set = |key: SettingKey, v: SettingValue| {
        if let Err(e) = host.set_setting(key, v) {
            log::warn!("pet_adventures: could not store a setting: {e:?}");
        }
    };
    if old.enabled != c.enabled { set(k.enabled, SettingValue::Toggle(c.enabled)); }
    if old.follow != c.follow { set(k.follow, SettingValue::Toggle(c.follow)); }
    if old.particles != c.particles { set(k.particles, SettingValue::Toggle(c.particles)); }
    if old.quality != c.quality { set(k.quality, SettingValue::Choice(c.quality)); }
    if old.distance != c.distance { set(k.distance, SettingValue::Range(f64::from(c.distance))); }
    if old.scale != c.scale { set(k.scale, SettingValue::Range(f64::from(c.scale))); }
    if old.hud != c.hud { set(k.hud, SettingValue::Toggle(c.hud)); }
    if old.perf != c.perf { set(k.perf, SettingValue::Toggle(c.perf)); }
    if old.messages != c.messages { set(k.messages, SettingValue::Toggle(c.messages)); }
    if old.nametag != c.nametag { set(k.nametag, SettingValue::Toggle(c.nametag)); }
    *CFG.lock().unwrap_or_else(|e| e.into_inner()) = c;
}

/// Shows a line above the hotbar.
pub fn say(host: &mut dyn ClientHost, msg: &str) {
    let _ = host.set_overlay_message(Text::literal(msg), false);
}

fn save_path(host: &dyn ClientHost) -> PathBuf {
    host.config_dir().join("pet_adventures").join("save.txt")
}

fn write_save(host: &dyn ClientHost, force: bool) {
    let snapshot = {
        let mut r = rt();
        if !r.loaded || !r.take_save(force) {
            return;
        }
        r.col.clone()
    };
    if let Err(e) = save::write(&save_path(host), &snapshot) {
        log::warn!("pet_adventures: could not save progress: {e}");
        rt().dirty = true;
    }
}

fn rename_equipped(text: &str) {
    let mut r = rt();
    if let Some(sp) = r.col.equipped {
        r.rename(sp, text);
    }
}

fn register_keys(r: &mut dyn Registrar) -> Option<Keys> {
    let mut add = |spec: SettingSpec, category: &str| -> Option<SettingKey> {
        let name = spec.key.clone();
        match r.register_setting(spec) {
            Ok(key) => {
                if let Err(err) = r.categorize_setting(&name, category) {
                    log::warn!("pet_adventures: category refused: {err:?}");
                }
                Some(key)
            }
            Err(err) => {
                log::error!("pet_adventures: setting {name} refused: {err:?}");
                None
            }
        }
    };
    let p = |s: &str| format!("pet_adventures.setting.{s}");
    let t = |s: &str| format!("pet_adventures.setting.{s}.tooltip");
    let (c1, c2) = ("pet_adventures.category.companion", "pet_adventures.category.display");
    let d = Cfg::default();
    Some(Keys {
        enabled: add(SettingSpec::toggle("enabled", p("enabled"), d.enabled).tooltip(t("enabled")), c1)?,
        follow: add(SettingSpec::toggle("follow", p("follow"), d.follow).tooltip(t("follow")), c1)?,
        particles: add(SettingSpec::toggle("particles", p("particles"), d.particles).tooltip(t("particles")), c1)?,
        quality: add(
            SettingSpec::choice("quality", p("quality"), config::QUALITY.iter().map(|q| format!("pet_adventures.quality.{}", q.to_lowercase())), d.quality)
                .tooltip(t("quality")),
            c1,
        )?,
        distance: add(
            SettingSpec::range("distance", p("distance"), f64::from(config::DIST_MIN), f64::from(config::DIST_MAX), 0.5, f64::from(d.distance)).tooltip(t("distance")),
            c1,
        )?,
        scale: add(
            SettingSpec::range("scale", p("scale"), f64::from(config::SCALE_MIN), f64::from(config::SCALE_MAX), 0.1, f64::from(d.scale)).tooltip(t("scale")),
            c1,
        )?,
        hud: add(SettingSpec::toggle("hud", p("hud"), d.hud).tooltip(t("hud")), c2)?,
        perf: add(SettingSpec::toggle("performance_mode", p("performance_mode"), d.perf).tooltip(t("performance_mode")), c2)?,
        messages: add(SettingSpec::toggle("messages", p("messages"), d.messages).tooltip(t("messages")), c2)?,
        nametag: add(SettingSpec::toggle("name_tag", p("name_tag"), d.nametag).tooltip(t("name_tag")), c2)?,
        config_version: add(SettingSpec::range("config_version", p("config_version"), 0.0, 1000.0, 1.0, 0.0).tooltip(t("config_version")), c2)?,
    })
}

#[derive(Default)]
struct State {
    menu: Option<ModKeyMappingRef>,
    pet: Option<ModKeyMappingRef>,
    trick: Option<ModKeyMappingRef>,
    migrated: bool,
}

#[derive(Default)]
struct Mod {
    state: Mutex<State>,
}

impl Mod {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn player_state(host: &dyn ClientHost) -> Option<(mod_api::PlayerRef, PlayerState)> {
    let player = host.local_player()?;
    let e = player.entity();
    let pos = e.position(host)?;
    let rot = e.rotation(host).unwrap_or([0.0, 0.0]);
    let eye = e.eye_position(host).unwrap_or([pos[0], pos[1] + 1.62, pos[2]]);
    let alive = e.is_alive(host).unwrap_or(true);
    Some((player, PlayerState { pos, yaw: rot[0], eye, alive }))
}

fn push_toast(sp: Species) {
    let secs = info(sp).rarity.toast_ticks() as f32 / 20.0;
    let mut t = lock_toasts();
    if t.len() < 6 {
        t.push(Toast { sp, born: Instant::now(), secs });
    }
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        match register_keys(r) {
            Some(keys) => {
                let _ = KEYS.set(keys);
            }
            None => log::error!("pet_adventures: settings could not be registered; the mod stays inactive"),
        }
        for (id, label) in [(KEY_MENU, "pet_adventures.key.menu"), (KEY_PET, "pet_adventures.key.pet"), (KEY_TRICK, "pet_adventures.key.trick")] {
            r.register_key_mapping(KeyRegistration::new(id, "key.keyboard.unknown").label(label).category("pet_adventures.key.category"));
        }
        if let Err(err) = r.register_config_screen(Arc::new(|_: &dyn ClientHost| true)) {
            log::error!("pet_adventures: config screen refused: {err}");
        }
    }

    fn client_setup(&self, context: &mut dyn ClientSetupContext, _event: &mut ClientSetupEvent) {
        let mut st = self.state();
        st.menu = context.mod_key_mapping(MOD_ID, KEY_MENU).ok();
        st.pet = context.mod_key_mapping(MOD_ID, KEY_PET).ok();
        st.trick = context.mod_key_mapping(MOD_ID, KEY_TRICK).ok();
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            return;
        }
        let size = [event.screen.rect[2], event.screen.rect[3]];
        let l = layout::Layout::new(size);
        event.widgets.add_widget(Box::new(Gui::new(size)));
        let current = {
            let r = rt();
            r.col.equipped.map(|s| r.col.entry(s).name.clone()).unwrap_or_default()
        };
        let field = TextField::new(l.field, progress::MAX_NAME)
            .value(current)
            .hint(Text::literal("Name your companion"))
            .on_change(|t, _h| rename_equipped(t))
            .on_submit(|t, _h| rename_equipped(t));
        event.widgets.add_text_field(field);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let Some(keys) = KEYS.get().copied() else { return };

        // first tick: load progress, settle the config version
        let first = {
            let mut r = rt();
            if r.loaded { false } else { r.loaded = true; true }
        };
        if first {
            let loaded = save::load(&save_path(host));
            let mut r = rt();
            let (page, sel) = (r.page, r.selected);
            *r = Runtime::new(loaded);
            r.loaded = true;
            r.page = page;
            if r.col.owned(sel) {
                r.selected = sel;
            }
        }
        {
            let mut st = self.state();
            if !st.migrated {
                st.migrated = true;
                let stored = host.setting_f64(keys.config_version).unwrap_or(0.0);
                if stored != CONFIG_VERSION {
                    let _ = host.set_setting(keys.config_version, SettingValue::Range(CONFIG_VERSION));
                }
            }
        }

        let cfg = read_cfg(host);
        *CFG.lock().unwrap_or_else(|e| e.into_inner()) = cfg;

        let player = player_state(host);
        let dim = host.dimension();
        let sample_biome = {
            let r = rt();
            r.tick % rt::BIOME_EVERY == 0
        };
        let biome = match (&player, sample_biome) {
            (Some((p, s)), true) => p.entity().level(&*host).and_then(|lv| {
                lv.client_biome(&*host, [s.pos[0].floor() as i32, (s.pos[1] + 1.0).floor() as i32, s.pos[2].floor() as i32])
            }),
            _ => None,
        };
        let events = {
            let mut r = rt();
            r.tick(player.as_ref().map(|(_, s)| s), dim, biome.as_deref(), &cfg)
        };
        for ev in events {
            match ev {
                Ev::Msg(m) => {
                    if cfg.messages {
                        say(host, &m);
                    }
                }
                Ev::Discovered(sp) => {
                    push_toast(sp);
                    if cfg.messages {
                        say(host, &format!("NEW COMPANION DISCOVERED: {}!", info(sp).name.to_uppercase()));
                    }
                }
                Ev::LevelUp(..) => {}
            }
        }
        lock_toasts().retain(|t| t.born.elapsed().as_secs_f32() < t.secs);

        let (menu, pet, trick) = {
            let st = self.state();
            (st.menu, st.pet, st.trick)
        };
        if let Some(m) = pet {
            while m.consume_click(host).unwrap_or(false) {
                let msg = rt().pet(&cfg);
                if let Some(msg) = msg {
                    if cfg.messages {
                        say(host, &msg);
                    }
                }
            }
        }
        if let Some(m) = trick {
            while m.consume_click(host).unwrap_or(false) {
                rt().trick();
            }
        }
        let reopen = {
            let mut r = rt();
            std::mem::take(&mut r.reopen)
        };
        if reopen && host.mod_screen() == Some(MOD_ID) {
            host.mod_screen_open(MOD_ID);
        }
        write_save(host, false);
        if let Some(m) = menu {
            if m.consume_click(host).unwrap_or(false) {
                host.mod_screen_open(MOD_ID);
            }
        }
    }

    fn client_stopping(&self, host: &mut dyn ClientHost, _event: &mut ClientStoppingEvent) {
        write_save(host, true);
    }

    fn client_level_unload(&self, host: &mut dyn ClientHost, _event: &mut ClientLevelUnloadEvent<'_>) {
        write_save(host, true);
    }

    fn submit_custom_geometry(&self, _host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
        let cfg = cached_cfg();
        let pt = event.view.partial_tick.clamp(0.0, 1.0);
        let (sp, stage, pos, yaw, mode, time, mode_time, look, speed, name) = {
            let r = rt();
            let Some(sp) = r.col.equipped else { return };
            if !cfg.enabled || !r.visible || !r.fol.placed {
                return;
            }
            let (pos, yaw) = r.fol.lerp(pt);
            let name = if cfg.nametag && !cfg.perf { Some(r.col.display_name(sp)) } else { None };
            (sp, r.col.stage(sp), pos, yaw, r.brain.mode, r.brain.time + pt * rt::TICK, r.brain.mode_time + pt * rt::TICK, r.look, r.fol.speed, name)
        };
        let cam = event.view.camera_position();
        let d2 = (cam[0] - pos[0]).powi(2) + (cam[1] - pos[1]).powi(2) + (cam[2] - pos[2]).powi(2);
        if d2 > config::DRAW_DISTANCE * config::DRAW_DISTANCE {
            return;
        }
        let mut guard = DRAW.lock().unwrap_or_else(|e| e.into_inner());
        let buf = guard.get_or_insert_with(DrawBuf::default);
        let model = match &buf.model {
            Some((s, st, m)) if *s == sp && *st == stage => m.clone(),
            _ => {
                let m = Arc::new(models::model(sp, stage));
                buf.model = Some((sp, stage, m.clone()));
                m
            }
        };
        let inp = Input { time, mode_time, look_yaw: look.0, look_pitch: look.1, speed };
        let pose = anim::pose(&info(sp).traits, mode, &inp, 0.3 + progress::idx(sp) as f32);
        buf.fx.clear();
        let mut n = cfg.particle_count();
        if stage == Stage::BestFriend && n > 0 {
            n += n / 2;
        }
        fx::particles(sp, time, n, pose.fx_boost, &mut buf.fx);
        let scale = cfg.world_scale();
        let pl = Placement { pos, yaw, scale };
        buf.quads.clear();
        let DrawBuf { scratch, quads, world, fx, .. } = buf;
        geom::build(&model, &pose, &pl, cam, fx, scratch, quads);
        world.clear();
        world.extend(quads.iter().map(|q| mod_api::WorldQuad::new(q.c, q.color, mod_api::WorldDepth::Tested)));
        if !world.is_empty() {
            if let Err(e) = event.draw.quads(world) {
                if !DRAW_WARNED.swap(true, Ordering::Relaxed) {
                    log::warn!("pet_adventures: world draw refused: {e:?}");
                }
            }
        }
        if let Some(name) = name {
            let top = pos[1] + f64::from(model.height * scale * pose.grow) + 0.1;
            let opts = mod_api::NameTagOptions::new(false, true, 0xF0).with_scale(0.02 * cfg.scale.max(0.8));
            let _ = event.draw.name_tag([pos[0], top, pos[2]], &Text::literal(name), opts);
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let cfg = cached_cfg();
        let d = &mut *event.draw;
        let [sw, _sh] = d.size();
        // discovery toasts, newest below the oldest
        {
            let toasts = lock_toasts();
            for (i, t) in toasts.iter().enumerate().take(3) {
                draw_toast(d, t, sw, i as f32);
            }
        }
        if !cfg.hud || !cfg.enabled || host.debug_overlay_visible() {
            return;
        }
        let (sp, name, stage, xp) = {
            let r = rt();
            let Some(sp) = r.col.equipped else { return };
            (sp, r.col.display_name(sp), r.col.stage(sp), r.col.entry(sp).xp)
        };
        let rc = info(sp).rarity.color();
        let (a, n) = stage_progress(xp);
        let w = 88.0;
        let (x, y) = (4.0, 4.0);
        d.fill([x, y, w, 26.0], 0xCC12141A);
        d.fill([x, y, 2.0, 26.0], rc);
        d.fill([x + 2.0, y, w - 2.0, 1.0], 0xFF2E3340);
        d.fill([x + 2.0, y + 25.0, w - 2.0, 1.0], 0xFF2E3340);
        let label = format!("{}  Lv {}", name, stage.level());
        let tw = d.text_width(&label) * 0.8;
        let k = if tw > w - 8.0 { 0.8 * (w - 8.0) / tw } else { 0.8 };
        d.text_scaled(&label, [x + 5.0, y + 3.0], k, rc, true);
        d.fill([x + 5.0, y + 15.0, w - 10.0, 5.0], 0xFF0C0E12);
        let f = if stage == Stage::BestFriend { 1.0 } else { a as f32 / n as f32 };
        d.fill([x + 5.0, y + 15.0, (w - 10.0) * f.clamp(0.0, 1.0), 5.0], 0xFFFF8A1F);
        d.text_scaled(stage.name(), [x + 5.0, y + 21.0], 0.5, 0xFF8A91A0, false);
    }
}

fn draw_toast(d: &mut dyn mod_api::DrawContext, t: &Toast, sw: f32, slot: f32) {
    let age = t.born.elapsed().as_secs_f32();
    let rem = (t.secs - age).max(0.0);
    // slide in over 0.4 s, slide out over the last 0.4 s
    let slide = (age / 0.4).min(1.0).min(rem / 0.4).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - slide) * (1.0 - slide);
    let inf = info(t.sp);
    let rc = inf.rarity.color();
    let (w, h) = (172.0, 42.0);
    let x = (sw - w) / 2.0;
    let y = -h + (h + 6.0 + slot * (h + 4.0)) * ease;
    let pulse = 0.5 + 0.5 * (age * 5.0).sin();
    let edge = match inf.rarity {
        Rarity::Common => rc,
        Rarity::Rare => rc,
        Rarity::Epic => mix(rc, 0xFFFFFFFF, 0.35 * pulse),
        Rarity::Legendary => mix(rc, 0xFFFFFFFF, 0.55 * pulse),
    };
    if inf.rarity >= Rarity::Rare {
        let g = if inf.rarity == Rarity::Rare { 0x30 } else { 0x48 };
        d.fill([x - 2.0, y - 2.0, w + 4.0, h + 4.0], (g << 24) | (rc & 0xFFFFFF));
    }
    d.fill([x, y, w, h], 0xF012141A);
    d.fill([x, y, w, 1.0], edge);
    d.fill([x, y + h - 1.0, w, 1.0], edge);
    d.fill([x, y, 1.0, h], edge);
    d.fill([x + w - 1.0, y, 1.0, h], edge);
    d.fill([x + 1.0, y + 1.0, w - 2.0, 2.0], rc);
    let px = 40usize;
    d.fill([x + 5.0, y + 5.0, 32.0, 32.0], previews::BG);
    let runs = previews::still(t.sp, Stage::Baby, px);
    let p = 32.0 / px as f32;
    for r in runs.iter() {
        d.fill([x + 5.0 + r.x as f32 * p, y + 5.0 + r.y as f32 * p, r.len as f32 * p + 0.2, p + 0.2], r.color);
    }
    let tx = x + 44.0;
    d.text_scaled("NEW COMPANION DISCOVERED!", [tx, y + 6.0], 0.55, rc, true);
    d.text_scaled(&inf.name.to_uppercase(), [tx, y + 15.0], 1.2, 0xFFEDEEF2, true);
    d.text_scaled(&format!("{} - {}", inf.rarity.name(), inf.title), [tx, y + 28.0], 0.6, 0xFF8A91A0, false);
    if inf.rarity == Rarity::Legendary {
        for i in 0..6 {
            let a = age * 2.0 + i as f32 * 1.047;
            let sx = x + w / 2.0 + (w / 2.0 + 3.0) * a.cos();
            let sy = y + h / 2.0 + (h / 2.0 + 3.0) * a.sin();
            d.fill([sx - 1.0, sy - 1.0, 2.0, 2.0], 0xFFFFE9A0);
        }
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        (x + (y - x) * t).round().clamp(0.0, 255.0) as u32
    };
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}
