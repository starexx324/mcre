// game-module-cfg: target_os = "android"
//! In-game renderer and multi-touch dispatcher for the New Controls system.
//! Reads compact `<name>.json` presets from `.minecraft/config/controls/` (selected via `active.txt`),
//! written by `ControlEditorActivity`. Zero MCPE controls or Bedrock textures.
use super::{HudAtlas, HudBatch};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use winit::event::TouchPhase;

const RELOAD_INTERVAL: Duration = Duration::from_millis(350);
const DEFAULT_BG_ARGB: u32 = 0x9900_0000;
const DEFAULT_STROKE_ARGB: u32 = 0xFFFF_FFFF;

#[derive(Clone, Debug)]
pub(super) enum ControlEvent {
    Key(String, bool),
    ToggleMouse,
    ToggleGui,
    ToggleKeyboard,
}

#[derive(Clone, Debug)]
struct NewBtn {
    name: String,
    cx: f32,
    cy: f32,
    /// Width in Android dp.
    w: f32,
    /// Height in Android dp.
    h: f32,
    map: [String; 4],
    bg_argb: u32,
    stroke_argb: u32,
    stroke_width: i32,
    corner_radius: i32,
    opacity: i32,
    in_game: bool,
    in_menus: bool,
    toggleable: bool,
    mouse_pass_thru: bool,
    swipeable: bool,
    image: String,
}

impl NewBtn {
    fn has_special_gui(&self) -> bool {
        self.map
            .iter()
            .any(|m| matches!(m.as_str(), "SPECIAL_GUI" | "GUI"))
    }
}

#[derive(Clone, Debug)]
struct NewStick {
    cx: f32,
    cy: f32,
    /// Width in Android dp.
    w: f32,
    /// Height in Android dp.
    h: f32,
    bg_argb: u32,
    stroke_argb: u32,
    stroke_width: i32,
    opacity: i32,
    in_game: bool,
    in_menus: bool,
    forward_lock: bool,
    absolute_tracking: bool,
    image: String,
}

pub(super) struct NewControls {
    buttons: Vec<NewBtn>,
    sticks: Vec<NewStick>,
    loaded: bool,
    active_file: String,
    active_mtime: Option<SystemTime>,
    json_mtime: Option<SystemTime>,
    last_check: Option<Instant>,
    /// Ref-counted active raw/mouse tokens held by buttons or joystick.
    key_counts: HashMap<String, usize>,
    /// Held finger -> button index (for direct non-swipeable buttons).
    finger_btn: HashMap<u64, usize>,
    /// Held finger -> active swipeable button index (None if finger moved off all swipeable buttons).
    swipe_finger: HashMap<u64, Option<usize>>,
    /// Per-button toggle latch state.
    toggles: Vec<bool>,
    /// Currently pressed visual indices (buttons with active touch or toggle).
    /// Active joystick state: `(finger_id, stick_idx, anchor_gui, knob_norm_xy)`.
    stick_state: Option<(u64, usize, [f32; 2], [f32; 2])>,
    /// Forward-lock latch for joysticks with `forward_lock`.
    forward_locked: bool,
    /// Joystick directions currently asserted (`[W, S, A, D]`).
    stick_dirs: [bool; 4],
    /// Camera look drag finger in world space: `(finger_id, last_norm_xy)`.
    look_finger: Option<(u64, [f32; 2])>,
    /// Cached pass-thru fingers so their release cleans up button keys without blocking menu/look release.
    pass_thru_fingers: HashSet<u64>,
}

impl Default for NewControls {
    fn default() -> Self {
        Self {
            buttons: Vec::new(),
            sticks: Vec::new(),
            loaded: false,
            active_file: String::new(),
            active_mtime: None,
            json_mtime: None,
            last_check: None,
            key_counts: HashMap::new(),
            finger_btn: HashMap::new(),
            swipe_finger: HashMap::new(),
            toggles: Vec::new(),
            stick_state: None,
            forward_locked: false,
            stick_dirs: [false; 4],
            look_finger: None,
            pass_thru_fingers: HashSet::new(),
        }
    }
}

impl NewControls {
    pub(super) fn held_tokens(&self) -> impl Iterator<Item = &str> {
        self.key_counts
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(tok, _)| tok.as_str())
    }

    pub(super) fn ensure_loaded(&mut self) {
        if !self.loaded {
            self.force_reload();
        }
    }

    pub(super) fn poll_reload(&mut self) {
        let now = Instant::now();
        if self.loaded
            && self
                .last_check
                .is_some_and(|t| now.duration_since(t) < RELOAD_INTERVAL)
        {
            return;
        }
        self.last_check = Some(now);
        let dir = controls_dir();
        let active_path = dir.join("active.txt");
        let active_mtime = file_mtime(&active_path);
        let wanted = read_active_name(&dir);
        let json_path = dir.join(&wanted);
        let json_mtime = file_mtime(&json_path);
        if !self.loaded
            || wanted != self.active_file
            || active_mtime != self.active_mtime
            || json_mtime != self.json_mtime
        {
            self.force_reload();
        }
    }

    pub(super) fn force_reload(&mut self) {
        let dir = controls_dir();
        let _ = fs::create_dir_all(&dir);
        let mut active = read_active_name(&dir);
        let mut path = dir.join(&active);
        if !path.is_file() {
            if let Some(first) = first_json_in(&dir) {
                active = first;
                path = dir.join(&active);
                let _ = fs::write(dir.join("active.txt"), active.as_bytes());
            } else {
                let (btns, sticks) = seed_defaults();
                let json = encode_compact_json(&btns, &sticks);
                active = "default.json".to_owned();
                path = dir.join(&active);
                let _ = fs::write(&path, json.as_bytes());
                let _ = fs::write(dir.join("active.txt"), active.as_bytes());
                self.buttons = btns;
                self.sticks = sticks;
                self.reset_runtime_state();
                self.active_file = active;
                self.active_mtime = file_mtime(&dir.join("active.txt"));
                self.json_mtime = file_mtime(&path);
                self.loaded = true;
                self.last_check = Some(Instant::now());
                return;
            }
        }
        match fs::read_to_string(&path).ok().and_then(|s| parse_json(&s)) {
            Some((btns, sticks)) => {
                self.buttons = btns;
                self.sticks = sticks;
            }
            None if !self.loaded => {
                let (btns, sticks) = seed_defaults();
                self.buttons = btns;
                self.sticks = sticks;
            }
            None => {}
        }
        self.reset_runtime_state();
        self.active_file = active;
        self.active_mtime = file_mtime(&dir.join("active.txt"));
        self.json_mtime = file_mtime(&path);
        self.loaded = true;
        self.last_check = Some(Instant::now());
    }

    fn reset_runtime_state(&mut self) {
        self.toggles = vec![false; self.buttons.len()];
        self.finger_btn.clear();
        self.swipe_finger.clear();
        self.pass_thru_fingers.clear();
        self.stick_state = None;
        self.forward_locked = false;
        self.stick_dirs = [false; 4];
        self.look_finger = None;
        self.key_counts.clear();
    }

    /// Release all transient held buttons, swipe fingers, joystick directions, and look drag.
    /// Keeps toggleable buttons latched if `clear_toggles` is false.
    pub(super) fn release_all(&mut self, clear_toggles: bool) -> Vec<ControlEvent> {
        let mut events = Vec::new();
        let held_btns: Vec<usize> = self.finger_btn.drain().map(|(_, i)| i).collect();
        for idx in held_btns {
            if let Some(btn) = self.buttons.get(idx).cloned()
                && !btn.toggleable
            {
                self.emit_button_release(&btn, &mut events);
            }
        }
        let swiped: Vec<Option<usize>> = self.swipe_finger.drain().map(|(_, i)| i).collect();
        for idx in swiped.into_iter().flatten() {
            if let Some(btn) = self.buttons.get(idx).cloned()
                && !btn.toggleable
            {
                self.emit_button_release(&btn, &mut events);
            }
        }
        self.pass_thru_fingers.clear();
        self.stick_state = None;
        self.look_finger = None;
        if clear_toggles {
            self.forward_locked = false;
            for idx in 0..self.toggles.len() {
                if self.toggles[idx] {
                    self.toggles[idx] = false;
                    if let Some(btn) = self.buttons.get(idx).cloned() {
                        self.emit_button_release(&btn, &mut events);
                    }
                }
            }
        }
        self.update_stick_dirs([0.0, 0.0], false, &mut events);
        events
    }

    pub(super) fn draw(
        &self,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        density: f32,
        in_menu: bool,
        in_world: bool,
        hide_gui: bool,
        global_opacity: f32,
    ) {
        if !in_menu && !in_world {
            return;
        }
        let global = global_opacity.clamp(0.0, 1.0);
        if global <= 0.01 && !hide_gui {
            return;
        }
        let vw = batch.width;
        let vh = batch.height;
        if vw <= 1.0 || vh <= 1.0 {
            return;
        }
        let d = density.max(1.0);
        let dp_to_gui = d / batch.scale.max(0.5);

        // Joysticks (hidden when HUD GUI is hidden)
        if !hide_gui {
            for (si, j) in self.sticks.iter().enumerate() {
                if !visible_in(j.in_game, j.in_menus, in_menu) {
                    continue;
                }
                let pw = j.w * dp_to_gui;
                let ph = j.h * dp_to_gui;
                let cx = j.cx * vw;
                let cy = j.cy * vh;
                let rad = pw.min(ph) * 0.5;
                let eff_op = (j.opacity as f32 / 100.0).clamp(0.0, 1.0) * global;
                if eff_op <= 0.01 {
                    continue;
                }
                let fill = if !j.image.is_empty() {
                    argb_to_abgr(0x6600_0000, eff_op)
                } else {
                    argb_to_abgr(j.bg_argb, eff_op)
                };
                draw_circle_fill(batch, atlas, cx, cy, rad, fill, 24);
                if j.image.is_empty() && j.stroke_width > 0 {
                    let sw = (j.stroke_width as f32 * 0.08).max(1.0 / d) * dp_to_gui;
                    let stroke = argb_to_abgr(j.stroke_argb, eff_op);
                    draw_circle_stroke(batch, atlas, cx, cy, rad, sw, stroke, 24);
                }
                let (kx, ky) = match self.stick_state {
                    Some((_, idx, anchor, norm)) if idx == si => {
                        let [ax, ay] = anchor;
                        let [nx, ny] = clamp_unit(norm);
                        (ax + nx * rad * 0.55, ay + ny * rad * 0.55)
                    }
                    _ if self.forward_locked && j.forward_lock => (cx, cy - rad * 0.55),
                    _ => (cx, cy),
                };
                let knob_fill = argb_to_abgr(0xAAFF_FFFF, eff_op);
                draw_circle_fill(batch, atlas, kx, ky, (rad * 0.34).max(4.0), knob_fill, 18);
            }
        }

        // Buttons
        for (bi, b) in self.buttons.iter().enumerate() {
            if !visible_in(b.in_game, b.in_menus, in_menu) {
                continue;
            }
            if hide_gui && !b.has_special_gui() {
                continue;
            }
            let pw = b.w * dp_to_gui;
            let ph = b.h * dp_to_gui;
            let left = b.cx * vw - pw * 0.5;
            let top = b.cy * vh - ph * 0.5;
            let eff_op = if hide_gui {
                (b.opacity as f32 / 100.0).clamp(0.25, 1.0)
            } else {
                (b.opacity as f32 / 100.0).clamp(0.0, 1.0) * global
            };
            if eff_op <= 0.01 {
                continue;
            }
            let active = self.is_btn_active(bi);
            let corner_r = (pw.min(ph) * 0.5) * (b.corner_radius.clamp(0, 100) as f32 / 100.0);
            let fill_argb = if !b.image.is_empty() {
                0x6600_0000
            } else {
                b.bg_argb
            };
            let fill = argb_to_abgr(fill_argb, eff_op);
            draw_round_rect_fill(batch, atlas, left, top, pw, ph, corner_r, fill);
            if active {
                let tint = argb_to_abgr(0x38FF_FFFF, eff_op.max(0.35));
                draw_round_rect_fill(batch, atlas, left, top, pw, ph, corner_r, tint);
            }
            if b.image.is_empty() && b.stroke_width > 0 {
                let sw = (b.stroke_width as f32 * 0.08).max(1.0 / d) * dp_to_gui;
                let stroke = argb_to_abgr(b.stroke_argb, eff_op);
                draw_round_rect_stroke(batch, atlas, left, top, pw, ph, corner_r, sw, stroke);
            }
            if active && b.toggleable {
                let ring = argb_to_abgr(0xFF64_B5F6, eff_op.max(0.5));
                let sw = (1.5 / d).max(0.6) * dp_to_gui;
                draw_round_rect_stroke(batch, atlas, left, top, pw, ph, corner_r, sw, ring);
            }
            if b.image.is_empty() && !b.name.is_empty() {
                let tw = HudBatch::text_width(atlas, &b.name);
                let tx = left + (pw - tw) * 0.5;
                let ty = top + (ph - 8.0) * 0.5;
                let text_col = argb_to_abgr(0xFFFF_FFFF, eff_op);
                batch.text(atlas, &b.name, tx, ty, text_col, true);
            }
        }
    }

    /// Returns `(consumed_by_control, emitted_events, triggered_haptic)`.
    /// When `consumed` is `false` on `Started`, the touch may fall through to hotbar / camera look / menu UI.
    pub(super) fn handle_touch(
        &mut self,
        finger: u64,
        phase: TouchPhase,
        gui_pos: [f32; 2],
        gui_size: [f32; 2],
        dp_to_gui: f32,
        in_menu: bool,
        hide_gui: bool,
    ) -> (bool, Vec<ControlEvent>, bool) {
        let mut events = Vec::new();
        let density = dp_to_gui.max(0.5);
        match phase {
            TouchPhase::Started => {
                // Hit buttons top-to-bottom (last drawn on top).
                if let Some(idx) = self.hit_btn(gui_pos, gui_size, density, in_menu, hide_gui) {
                    let btn = self.buttons[idx].clone();
                    let pass_thru = btn.mouse_pass_thru;
                    if btn.toggleable {
                        let on = self.toggles.get(idx).copied().unwrap_or(false);
                        let next = !on;
                        if let Some(slot) = self.toggles.get_mut(idx) {
                            *slot = next;
                        }
                        if next {
                            self.emit_button_press(&btn, &mut events);
                        } else {
                            self.emit_button_release(&btn, &mut events);
                        }
                        if !pass_thru {
                            self.finger_btn.insert(finger, idx);
                        }
                    } else if btn.swipeable {
                        self.swipe_finger.insert(finger, Some(idx));
                        self.emit_button_press(&btn, &mut events);
                    } else {
                        self.finger_btn.insert(finger, idx);
                        self.emit_button_press(&btn, &mut events);
                    }
                    if pass_thru {
                        self.pass_thru_fingers.insert(finger);
                        return (false, events, true);
                    }
                    return (true, events, true);
                }
                if !hide_gui
                    && self.stick_state.is_none()
                    && let Some(si) = self.hit_stick(gui_pos, gui_size, density, in_menu)
                {
                    let stick = self.sticks[si].clone();
                    let anchor = if stick.absolute_tracking {
                        gui_pos
                    } else {
                        [stick.cx * gui_size[0], stick.cy * gui_size[1]]
                    };
                    let rad = (stick.w.min(stick.h) * 0.5) * density;
                    let norm = if rad > 1.0 {
                        [(gui_pos[0] - anchor[0]) / rad, (gui_pos[1] - anchor[1]) / rad]
                    } else {
                        [0.0, 0.0]
                    };
                    if stick.forward_lock && norm[1] > 0.35 {
                        self.forward_locked = false;
                    }
                    self.stick_state = Some((finger, si, anchor, norm));
                    self.update_stick_dirs(norm, stick.forward_lock, &mut events);
                    return (true, events, true);
                }
                (false, events, false)
            }
            TouchPhase::Moved => {
                if let Some((sf, si, anchor, _)) = self.stick_state
                    && sf == finger
                {
                    let stick = self.sticks[si].clone();
                    let rad = (stick.w.min(stick.h) * 0.5) * density;
                    let norm = if rad > 1.0 {
                        [(gui_pos[0] - anchor[0]) / rad, (gui_pos[1] - anchor[1]) / rad]
                    } else {
                        [0.0, 0.0]
                    };
                    if stick.forward_lock {
                        if norm[1] < -1.25 && norm[0].abs() < 0.7 {
                            self.forward_locked = true;
                        } else if norm[1] > 0.35 {
                            self.forward_locked = false;
                        }
                    }
                    self.stick_state = Some((sf, si, anchor, norm));
                    self.update_stick_dirs(norm, stick.forward_lock, &mut events);
                    return (true, events, false);
                }
                if let Some(prev_opt) = self.swipe_finger.get(&finger).copied() {
                    let next_opt = self
                        .hit_btn(gui_pos, gui_size, density, in_menu, hide_gui)
                        .filter(|&i| self.buttons[i].swipeable);
                    if prev_opt != next_opt {
                        if let Some(pi) = prev_opt {
                            let prev_btn = self.buttons[pi].clone();
                            if !prev_btn.toggleable {
                                self.emit_button_release(&prev_btn, &mut events);
                            }
                        }
                        if let Some(ni) = next_opt {
                            let next_btn = self.buttons[ni].clone();
                            if !next_btn.toggleable {
                                self.emit_button_press(&next_btn, &mut events);
                            }
                        }
                        self.swipe_finger.insert(finger, next_opt);
                    }
                    return (true, events, false);
                }
                if self.finger_btn.contains_key(&finger) {
                    let pass_thru = self.pass_thru_fingers.contains(&finger);
                    return (!pass_thru, events, false);
                }
                (false, events, false)
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                let pass_thru = self.pass_thru_fingers.remove(&finger);
                if let Some((sf, si, _, _)) = self.stick_state
                    && sf == finger
                {
                    let fl = self.sticks.get(si).is_some_and(|s| s.forward_lock);
                    self.stick_state = None;
                    if phase == TouchPhase::Cancelled {
                        self.forward_locked = false;
                    }
                    self.update_stick_dirs([0.0, 0.0], fl, &mut events);
                    return (true, events, false);
                }
                if let Some(prev_opt) = self.swipe_finger.remove(&finger) {
                    if let Some(pi) = prev_opt {
                        let btn = self.buttons[pi].clone();
                        if !btn.toggleable {
                            self.emit_button_release(&btn, &mut events);
                        }
                    }
                    return (!pass_thru, events, false);
                }
                if let Some(idx) = self.finger_btn.remove(&finger) {
                    let btn = self.buttons[idx].clone();
                    if !btn.toggleable {
                        self.emit_button_release(&btn, &mut events);
                    }
                    return (!pass_thru, events, false);
                }
                (false, events, false)
            }
        }
    }

    pub(super) fn start_look(&mut self, finger: u64, norm_pos: [f32; 2]) {
        if self.look_finger.is_none() {
            self.look_finger = Some((finger, norm_pos));
        }
    }

    pub(super) fn move_look(&mut self, finger: u64, norm_pos: [f32; 2]) -> Option<[f32; 2]> {
        let (lf, last) = self.look_finger.as_mut()?;
        if *lf != finger {
            return None;
        }
        let delta = [norm_pos[0] - last[0], norm_pos[1] - last[1]];
        *last = norm_pos;
        Some(delta)
    }

    pub(super) fn end_look(&mut self, finger: u64) -> bool {
        if self.look_finger.is_some_and(|(lf, _)| lf == finger) {
            self.look_finger = None;
            true
        } else {
            false
        }
    }

    fn hit_btn(
        &self,
        gui_pos: [f32; 2],
        gui_size: [f32; 2],
        dp_to_gui: f32,
        in_menu: bool,
        hide_gui: bool,
    ) -> Option<usize> {
        let [vw, vh] = gui_size;
        for (i, b) in self.buttons.iter().enumerate().rev() {
            if !visible_in(b.in_game, b.in_menus, in_menu) {
                continue;
            }
            if hide_gui && !b.has_special_gui() {
                continue;
            }
            let pw = b.w * dp_to_gui;
            let ph = b.h * dp_to_gui;
            let cx = b.cx * vw;
            let cy = b.cy * vh;
            if (cx - pw * 0.5..=cx + pw * 0.5).contains(&gui_pos[0])
                && (cy - ph * 0.5..=cy + ph * 0.5).contains(&gui_pos[1])
            {
                return Some(i);
            }
        }
        None
    }

    fn hit_stick(
        &self,
        gui_pos: [f32; 2],
        gui_size: [f32; 2],
        dp_to_gui: f32,
        in_menu: bool,
    ) -> Option<usize> {
        let [vw, vh] = gui_size;
        for (i, j) in self.sticks.iter().enumerate().rev() {
            if !visible_in(j.in_game, j.in_menus, in_menu) {
                continue;
            }
            let pw = j.w * dp_to_gui;
            let ph = j.h * dp_to_gui;
            let cx = j.cx * vw;
            let cy = j.cy * vh;
            if (cx - pw * 0.5..=cx + pw * 0.5).contains(&gui_pos[0])
                && (cy - ph * 0.5..=cy + ph * 0.5).contains(&gui_pos[1])
            {
                return Some(i);
            }
        }
        None
    }

    fn is_btn_active(&self, idx: usize) -> bool {
        self.toggles.get(idx).copied().unwrap_or(false)
            || self.finger_btn.values().any(|&i| i == idx)
            || self.swipe_finger.values().any(|&o| o == Some(idx))
    }

    fn emit_button_press(&mut self, btn: &NewBtn, events: &mut Vec<ControlEvent>) {
        for raw in &btn.map {
            match map_editor_token(raw) {
                MappedToken::None => {}
                MappedToken::ToggleMouse => events.push(ControlEvent::ToggleMouse),
                MappedToken::ToggleGui => events.push(ControlEvent::ToggleGui),
                MappedToken::ToggleKeyboard => events.push(ControlEvent::ToggleKeyboard),
                MappedToken::Input(tok) => {
                    let count = self.key_counts.entry(tok.to_owned()).or_insert(0);
                    *count += 1;
                    if *count == 1 {
                        events.push(ControlEvent::Key(tok.to_owned(), true));
                    }
                }
            }
        }
    }

    fn emit_button_release(&mut self, btn: &NewBtn, events: &mut Vec<ControlEvent>) {
        for raw in &btn.map {
            if let MappedToken::Input(tok) = map_editor_token(raw) {
                let release = if let Some(count) = self.key_counts.get_mut(tok) {
                    *count = count.saturating_sub(1);
                    *count == 0
                } else {
                    false
                };
                if release {
                    self.key_counts.remove(tok);
                    events.push(ControlEvent::Key(tok.to_owned(), false));
                }
            }
        }
    }

    fn update_stick_dirs(
        &mut self,
        norm: [f32; 2],
        allow_lock: bool,
        events: &mut Vec<ControlEvent>,
    ) {
        let want = [
            norm[1] < -0.25 || (allow_lock && self.forward_locked),
            norm[1] > 0.25,
            norm[0] < -0.25,
            norm[0] > 0.25,
        ];
        const TOKENS: [&str; 4] = [
            "key.keyboard.w",
            "key.keyboard.s",
            "key.keyboard.a",
            "key.keyboard.d",
        ];
        for i in 0..4 {
            if want[i] != self.stick_dirs[i] {
                self.stick_dirs[i] = want[i];
                let tok = TOKENS[i];
                if want[i] {
                    let count = self.key_counts.entry(tok.to_owned()).or_insert(0);
                    *count += 1;
                    if *count == 1 {
                        events.push(ControlEvent::Key(tok.to_owned(), true));
                    }
                } else if let Some(count) = self.key_counts.get_mut(tok) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        self.key_counts.remove(tok);
                        events.push(ControlEvent::Key(tok.to_owned(), false));
                    }
                }
            }
        }
    }
}

fn visible_in(in_game: bool, in_menus: bool, is_menu: bool) -> bool {
    if is_menu { in_menus } else { in_game }
}

fn clamp_unit([x, y]: [f32; 2]) -> [f32; 2] {
    let len = (x * x + y * y).sqrt();
    if len > 1.0 {
        [x / len, y / len]
    } else {
        [x, y]
    }
}

enum MappedToken<'a> {
    None,
    ToggleMouse,
    ToggleGui,
    ToggleKeyboard,
    Input(&'a str),
}

fn map_editor_token(raw: &str) -> MappedToken<'_> {
    let t = raw.trim();
    match t {
        "" | "UNKNOWN" => MappedToken::None,
        "SPECIAL_MOUSE" | "VIRTUAL_MOUSE" => MappedToken::ToggleMouse,
        "SPECIAL_GUI" | "GUI" => MappedToken::ToggleGui,
        "SPECIAL_KEYBOARD" | "KEYBOARD" => MappedToken::ToggleKeyboard,
        "MOUSE_LEFT" => MappedToken::Input("key.mouse.left"),
        "MOUSE_RIGHT" => MappedToken::Input("key.mouse.right"),
        "MOUSE_MIDDLE" => MappedToken::Input("key.mouse.middle"),
        "KEY_W" | "W" => MappedToken::Input("key.keyboard.w"),
        "KEY_A" | "A" => MappedToken::Input("key.keyboard.a"),
        "KEY_S" | "S" => MappedToken::Input("key.keyboard.s"),
        "KEY_D" | "D" => MappedToken::Input("key.keyboard.d"),
        "KEY_SPACE" | "SPACE" => MappedToken::Input("key.keyboard.space"),
        "KEY_LEFT_SHIFT" | "SHIFT" => MappedToken::Input("key.keyboard.left.shift"),
        "KEY_RIGHT_SHIFT" => MappedToken::Input("key.keyboard.right.shift"),
        "KEY_LEFT_CONTROL" | "CTRL" => MappedToken::Input("key.keyboard.left.control"),
        "KEY_RIGHT_CONTROL" => MappedToken::Input("key.keyboard.right.control"),
        "KEY_LEFT_ALT" | "ALT" => MappedToken::Input("key.keyboard.left.alt"),
        "KEY_RIGHT_ALT" => MappedToken::Input("key.keyboard.right.alt"),
        "KEY_TAB" | "TAB" => MappedToken::Input("key.keyboard.tab"),
        "KEY_ESCAPE" | "ESC" => MappedToken::Input("key.keyboard.escape"),
        "KEY_ENTER" | "ENTER" => MappedToken::Input("key.keyboard.enter"),
        "KEY_BACKSPACE" => MappedToken::Input("key.keyboard.backspace"),
        "KEY_Q" | "Q" | "DROP" => MappedToken::Input("key.keyboard.q"),
        "KEY_E" | "E" | "INV" => MappedToken::Input("key.keyboard.e"),
        "KEY_R" => MappedToken::Input("key.keyboard.r"),
        "KEY_T" | "T" | "CHAT" => MappedToken::Input("key.keyboard.t"),
        "KEY_Y" => MappedToken::Input("key.keyboard.y"),
        "KEY_U" => MappedToken::Input("key.keyboard.u"),
        "KEY_I" => MappedToken::Input("key.keyboard.i"),
        "KEY_O" => MappedToken::Input("key.keyboard.o"),
        "KEY_P" => MappedToken::Input("key.keyboard.p"),
        "KEY_F" | "F" | "SWAP" => MappedToken::Input("key.keyboard.f"),
        "KEY_G" => MappedToken::Input("key.keyboard.g"),
        "KEY_H" => MappedToken::Input("key.keyboard.h"),
        "KEY_J" => MappedToken::Input("key.keyboard.j"),
        "KEY_K" => MappedToken::Input("key.keyboard.k"),
        "KEY_L" => MappedToken::Input("key.keyboard.l"),
        "KEY_Z" => MappedToken::Input("key.keyboard.z"),
        "KEY_X" => MappedToken::Input("key.keyboard.x"),
        "KEY_C" => MappedToken::Input("key.keyboard.c"),
        "KEY_V" => MappedToken::Input("key.keyboard.v"),
        "KEY_B" => MappedToken::Input("key.keyboard.b"),
        "KEY_N" => MappedToken::Input("key.keyboard.n"),
        "KEY_M" => MappedToken::Input("key.keyboard.m"),
        "KEY_0" => MappedToken::Input("key.keyboard.0"),
        "KEY_1" | "1" => MappedToken::Input("key.keyboard.1"),
        "KEY_2" | "2" => MappedToken::Input("key.keyboard.2"),
        "KEY_3" | "3" => MappedToken::Input("key.keyboard.3"),
        "KEY_4" | "4" => MappedToken::Input("key.keyboard.4"),
        "KEY_5" | "5" => MappedToken::Input("key.keyboard.5"),
        "KEY_6" | "6" => MappedToken::Input("key.keyboard.6"),
        "KEY_7" | "7" => MappedToken::Input("key.keyboard.7"),
        "KEY_8" | "8" => MappedToken::Input("key.keyboard.8"),
        "KEY_9" | "9" => MappedToken::Input("key.keyboard.9"),
        "KEY_F1" | "F1" => MappedToken::Input("key.keyboard.f1"),
        "KEY_F2" | "F2" => MappedToken::Input("key.keyboard.f2"),
        "KEY_F3" | "F3" | "DEBUG" => MappedToken::Input("key.keyboard.f3"),
        "KEY_F4" | "F4" => MappedToken::Input("key.keyboard.f4"),
        "KEY_F5" | "F5" | "PERSPECTIVE" => MappedToken::Input("key.keyboard.f5"),
        "KEY_F6" | "F6" => MappedToken::Input("key.keyboard.f6"),
        "KEY_F7" | "F7" => MappedToken::Input("key.keyboard.f7"),
        "KEY_F8" | "F8" => MappedToken::Input("key.keyboard.f8"),
        "KEY_F9" | "F9" => MappedToken::Input("key.keyboard.f9"),
        "KEY_F10" | "F10" => MappedToken::Input("key.keyboard.f10"),
        "KEY_F11" | "F11" => MappedToken::Input("key.keyboard.f11"),
        "KEY_F12" | "F12" => MappedToken::Input("key.keyboard.f12"),
        "KEY_SLASH" | "/" => MappedToken::Input("key.keyboard.slash"),
        "KEY_PERIOD" => MappedToken::Input("key.keyboard.period"),
        "KEY_COMMA" => MappedToken::Input("key.keyboard.comma"),
        "KEY_MINUS" => MappedToken::Input("key.keyboard.minus"),
        "KEY_EQUAL" => MappedToken::Input("key.keyboard.equal"),
        "KEY_GRAVE_ACCENT" => MappedToken::Input("key.keyboard.grave.accent"),
        "KEY_UP" => MappedToken::Input("key.keyboard.up"),
        "KEY_DOWN" => MappedToken::Input("key.keyboard.down"),
        "KEY_LEFT" => MappedToken::Input("key.keyboard.left"),
        "KEY_RIGHT" => MappedToken::Input("key.keyboard.right"),
        other if other.starts_with("key.") || other.starts_with("action:") => {
            MappedToken::Input(other)
        }
        _ => MappedToken::None,
    }
}

fn controls_dir() -> PathBuf {
    let home = horizon_client::logging::game_home();
    horizon_client::logging::controls_dir(&home)
}

fn read_active_name(dir: &Path) -> String {
    fs::read_to_string(dir.join("active.txt"))
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty() && !s.contains('/') && !s.contains('\\'))
        .map(|s| {
            if s.to_ascii_lowercase().ends_with(".json") {
                s
            } else {
                format!("{s}.json")
            }
        })
        .unwrap_or_else(|| "default.json".to_owned())
}

fn first_json_in(dir: &Path) -> Option<String> {
    let mut files: Vec<String> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_str()?;
            (p.is_file() && name.to_ascii_lowercase().ends_with(".json")).then(|| name.to_owned())
        })
        .collect();
    files.sort();
    files.into_iter().next()
}

fn file_mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

fn parse_hex_argb(raw: &str, fallback: u32) -> u32 {
    let s = raw.trim().trim_start_matches('#');
    match s.len() {
        6 => u32::from_str_radix(s, 16)
            .map(|rgb| 0xFF00_0000 | rgb)
            .unwrap_or(fallback),
        8 => u32::from_str_radix(s, 16).unwrap_or(fallback),
        _ => fallback,
    }
}

fn to_hex_argb(argb: u32) -> String {
    format!("#{argb:08X}")
}

fn argb_to_abgr(argb: u32, opacity: f32) -> u32 {
    let a = (((argb >> 24) & 0xFF) as f32 * opacity.clamp(0.0, 1.0)).round() as u32;
    let r = (argb >> 16) & 0xFF;
    let g = (argb >> 8) & 0xFF;
    let b = argb & 0xFF;
    (a.min(255) << 24) | (b << 16) | (g << 8) | r
}

fn parse_json(text: &str) -> Option<(Vec<NewBtn>, Vec<NewStick>)> {
    let root: Value = serde_json::from_str(text).ok()?;
    let mut buttons = Vec::new();
    if let Some(ba) = root.get("b").and_then(Value::as_array) {
        for o in ba {
            let mut map = [
                "UNKNOWN".to_owned(),
                "UNKNOWN".to_owned(),
                "UNKNOWN".to_owned(),
                "UNKNOWN".to_owned(),
            ];
            if let Some(ma) = o.get("m").and_then(Value::as_array) {
                for (k, v) in ma.iter().take(4).enumerate() {
                    if let Some(s) = v.as_str() {
                        map[k] = s.to_owned();
                    }
                }
            }
            let bg_argb = o
                .get("bg")
                .and_then(Value::as_str)
                .map_or(DEFAULT_BG_ARGB, |s| parse_hex_argb(s, DEFAULT_BG_ARGB));
            let stroke_argb = o
                .get("sc")
                .and_then(Value::as_str)
                .map_or(DEFAULT_STROKE_ARGB, |s| {
                    parse_hex_argb(s, DEFAULT_STROKE_ARGB)
                });
            buttons.push(NewBtn {
                name: o
                    .get("n")
                    .and_then(Value::as_str)
                    .unwrap_or("NEW")
                    .to_owned(),
                cx: o.get("x").and_then(Value::as_f64).unwrap_or(0.5) as f32,
                cy: o.get("y").and_then(Value::as_f64).unwrap_or(0.5) as f32,
                w: o.get("w").and_then(Value::as_f64).unwrap_or(64.0) as f32,
                h: o.get("h").and_then(Value::as_f64).unwrap_or(64.0) as f32,
                map,
                bg_argb,
                stroke_argb,
                stroke_width: o.get("sw").and_then(Value::as_i64).unwrap_or(0) as i32,
                corner_radius: o.get("cr").and_then(Value::as_i64).unwrap_or(0) as i32,
                opacity: o.get("op").and_then(Value::as_i64).unwrap_or(100) as i32,
                in_game: o.get("ig").and_then(Value::as_i64).unwrap_or(1) != 0,
                in_menus: o.get("im").and_then(Value::as_i64).unwrap_or(1) != 0,
                toggleable: o.get("tg").and_then(Value::as_i64).unwrap_or(0) != 0,
                mouse_pass_thru: o.get("mp").and_then(Value::as_i64).unwrap_or(0) != 0,
                swipeable: o.get("sp").and_then(Value::as_i64).unwrap_or(0) != 0,
                image: o
                    .get("img")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            });
        }
    }
    let mut sticks = Vec::new();
    if let Some(ja) = root.get("j").and_then(Value::as_array) {
        for o in ja {
            let bg_argb = o
                .get("bg")
                .and_then(Value::as_str)
                .map_or(DEFAULT_BG_ARGB, |s| parse_hex_argb(s, DEFAULT_BG_ARGB));
            let stroke_argb = o
                .get("sc")
                .and_then(Value::as_str)
                .map_or(DEFAULT_STROKE_ARGB, |s| {
                    parse_hex_argb(s, DEFAULT_STROKE_ARGB)
                });
            sticks.push(NewStick {
                cx: o.get("x").and_then(Value::as_f64).unwrap_or(0.2) as f32,
                cy: o.get("y").and_then(Value::as_f64).unwrap_or(0.72) as f32,
                w: o.get("w").and_then(Value::as_f64).unwrap_or(150.0) as f32,
                h: o.get("h").and_then(Value::as_f64).unwrap_or(150.0) as f32,
                bg_argb,
                stroke_argb,
                stroke_width: o.get("sw").and_then(Value::as_i64).unwrap_or(0) as i32,
                opacity: o.get("op").and_then(Value::as_i64).unwrap_or(100) as i32,
                in_game: o.get("ig").and_then(Value::as_i64).unwrap_or(1) != 0,
                in_menus: o.get("im").and_then(Value::as_i64).unwrap_or(1) != 0,
                forward_lock: o.get("fl").and_then(Value::as_i64).unwrap_or(0) != 0,
                absolute_tracking: o.get("at").and_then(Value::as_i64).unwrap_or(0) != 0,
                image: o
                    .get("img")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            });
        }
    }
    Some((buttons, sticks))
}

fn encode_compact_json(buttons: &[NewBtn], sticks: &[NewStick]) -> String {
    let ba: Vec<Value> = buttons
        .iter()
        .map(|b| {
            let mut o = serde_json::Map::new();
            o.insert("n".into(), Value::from(b.name.as_str()));
            o.insert("x".into(), Value::from((b.cx * 1000.0).round() / 1000.0));
            o.insert("y".into(), Value::from((b.cy * 1000.0).round() / 1000.0));
            o.insert("w".into(), Value::from((b.w * 10.0).round() / 10.0));
            o.insert("h".into(), Value::from((b.h * 10.0).round() / 10.0));
            o.insert(
                "m".into(),
                Value::Array(b.map.iter().map(|s| Value::from(s.as_str())).collect()),
            );
            if !b.image.is_empty() {
                o.insert("img".into(), Value::from(b.image.as_str()));
            } else {
                o.insert("bg".into(), Value::from(to_hex_argb(b.bg_argb)));
                o.insert("sc".into(), Value::from(to_hex_argb(b.stroke_argb)));
                if b.stroke_width != 0 {
                    o.insert("sw".into(), Value::from(b.stroke_width));
                }
                if b.corner_radius != 0 {
                    o.insert("cr".into(), Value::from(b.corner_radius));
                }
            }
            if b.opacity != 100 {
                o.insert("op".into(), Value::from(b.opacity));
            }
            if !b.in_game {
                o.insert("ig".into(), Value::from(0));
            }
            if !b.in_menus {
                o.insert("im".into(), Value::from(0));
            }
            if b.toggleable {
                o.insert("tg".into(), Value::from(1));
            }
            if b.mouse_pass_thru {
                o.insert("mp".into(), Value::from(1));
            }
            if b.swipeable {
                o.insert("sp".into(), Value::from(1));
            }
            Value::Object(o)
        })
        .collect();
    let ja: Vec<Value> = sticks
        .iter()
        .map(|j| {
            let mut o = serde_json::Map::new();
            o.insert("x".into(), Value::from((j.cx * 1000.0).round() / 1000.0));
            o.insert("y".into(), Value::from((j.cy * 1000.0).round() / 1000.0));
            o.insert("w".into(), Value::from((j.w * 10.0).round() / 10.0));
            o.insert("h".into(), Value::from((j.h * 10.0).round() / 10.0));
            o.insert("bg".into(), Value::from(to_hex_argb(j.bg_argb)));
            o.insert("sc".into(), Value::from(to_hex_argb(j.stroke_argb)));
            if j.stroke_width != 0 {
                o.insert("sw".into(), Value::from(j.stroke_width));
            }
            if j.opacity != 100 {
                o.insert("op".into(), Value::from(j.opacity));
            }
            if !j.in_game {
                o.insert("ig".into(), Value::from(0));
            }
            if !j.in_menus {
                o.insert("im".into(), Value::from(0));
            }
            if j.forward_lock {
                o.insert("fl".into(), Value::from(1));
            }
            if j.absolute_tracking {
                o.insert("at".into(), Value::from(1));
            }
            Value::Object(o)
        })
        .collect();
    let mut root = serde_json::Map::new();
    root.insert("b".into(), Value::Array(ba));
    root.insert("j".into(), Value::Array(ja));
    Value::Object(root).to_string()
}

fn preset_btn(name: &str, cx: f32, cy: f32, w: f32, h: f32, key: &str, in_menus: bool) -> NewBtn {
    NewBtn {
        name: name.to_owned(),
        cx,
        cy,
        w,
        h,
        map: [
            key.to_owned(),
            "UNKNOWN".to_owned(),
            "UNKNOWN".to_owned(),
            "UNKNOWN".to_owned(),
        ],
        bg_argb: DEFAULT_BG_ARGB,
        stroke_argb: DEFAULT_STROKE_ARGB,
        stroke_width: 0,
        corner_radius: 0,
        opacity: 100,
        in_game: true,
        in_menus,
        toggleable: false,
        mouse_pass_thru: false,
        swipeable: false,
        image: String::new(),
    }
}

fn seed_defaults() -> (Vec<NewBtn>, Vec<NewStick>) {
    let buttons = vec![
        preset_btn("DEBUG", 0.055, 0.06, 68.0, 32.0, "KEY_F3", true),
        preset_btn("CHAT", 0.145, 0.06, 62.0, 32.0, "KEY_T", false),
        preset_btn("KEYBOARD", 0.24, 0.06, 76.0, 32.0, "SPECIAL_KEYBOARD", true),
        preset_btn("TAB", 0.34, 0.06, 54.0, 32.0, "KEY_TAB", false),
        preset_btn("3RD", 0.055, 0.145, 68.0, 32.0, "KEY_F5", false),
        preset_btn("MOUSE", 0.945, 0.06, 68.0, 32.0, "SPECIAL_MOUSE", true),
        preset_btn("PRI", 0.055, 0.65, 52.0, 52.0, "MOUSE_LEFT", false),
        preset_btn("▲", 0.125, 0.65, 52.0, 52.0, "KEY_W", false),
        preset_btn("SEC", 0.195, 0.65, 52.0, 52.0, "MOUSE_RIGHT", false),
        preset_btn("◄", 0.055, 0.77, 52.0, 52.0, "KEY_A", false),
        preset_btn("◇", 0.125, 0.77, 52.0, 52.0, "KEY_LEFT_SHIFT", true),
        preset_btn("►", 0.195, 0.77, 52.0, 52.0, "KEY_D", false),
        preset_btn("GUI", 0.055, 0.89, 52.0, 52.0, "SPECIAL_GUI", true),
        preset_btn("▼", 0.125, 0.89, 52.0, 52.0, "KEY_S", false),
        preset_btn("INV", 0.195, 0.89, 52.0, 52.0, "KEY_E", true),
        preset_btn("JUMP", 0.90, 0.80, 60.0, 60.0, "KEY_SPACE", false),
    ];
    (buttons, Vec::new())
}

fn draw_round_rect_fill(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: u32,
) {
    let rad = r.clamp(0.0, w.min(h) * 0.5);
    if rad < 0.75 {
        batch.fill(atlas, x, y, w, h, color);
        return;
    }
    // Non-overlapping center + side strips so semi-transparent colors stay uniform.
    batch.fill(atlas, x + rad, y, w - 2.0 * rad, h, color);
    batch.fill(atlas, x, y + rad, rad, h - 2.0 * rad, color);
    batch.fill(atlas, x + w - rad, y + rad, rad, h - 2.0 * rad, color);
    const SEG: usize = 6;
    let corners = [
        (x + w - rad, y + rad, -std::f32::consts::FRAC_PI_2, 0.0),
        (x + w - rad, y + h - rad, 0.0, std::f32::consts::FRAC_PI_2),
        (
            x + rad,
            y + h - rad,
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
        (
            x + rad,
            y + rad,
            std::f32::consts::PI,
            std::f32::consts::PI * 1.5,
        ),
    ];
    for (cx, cy, a0, a1) in corners {
        for i in 0..SEG {
            let t0 = a0 + (a1 - a0) * (i as f32 / SEG as f32);
            let t1 = a0 + (a1 - a0) * ((i + 1) as f32 / SEG as f32);
            let p0 = [cx + rad * t0.cos(), cy + rad * t0.sin()];
            let p1 = [cx + rad * t1.cos(), cy + rad * t1.sin()];
            batch.fill_quad(atlas, [[cx, cy], [cx, cy], p0, p1], color);
        }
    }
}

fn draw_round_rect_stroke(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    stroke_w: f32,
    color: u32,
) {
    let sw = stroke_w.max(0.5);
    let rad = r.clamp(0.0, w.min(h) * 0.5);
    if rad < 0.75 {
        batch.fill(atlas, x, y, w, sw, color);
        batch.fill(atlas, x, y + h - sw, w, sw, color);
        batch.fill(atlas, x, y + sw, sw, (h - 2.0 * sw).max(0.0), color);
        batch.fill(
            atlas,
            x + w - sw,
            y + sw,
            sw,
            (h - 2.0 * sw).max(0.0),
            color,
        );
        return;
    }
    const SEG: usize = 6;
    let mut pts = Vec::with_capacity((SEG + 1) * 4);
    let corners = [
        (x + w - rad, y + rad, -std::f32::consts::FRAC_PI_2, 0.0),
        (x + w - rad, y + h - rad, 0.0, std::f32::consts::FRAC_PI_2),
        (
            x + rad,
            y + h - rad,
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
        (
            x + rad,
            y + rad,
            std::f32::consts::PI,
            std::f32::consts::PI * 1.5,
        ),
    ];
    for (cx, cy, a0, a1) in corners {
        for i in 0..=SEG {
            let t = a0 + (a1 - a0) * (i as f32 / SEG as f32);
            pts.push([cx + rad * t.cos(), cy + rad * t.sin()]);
        }
    }
    let n = pts.len();
    for i in 0..n {
        draw_segment(batch, atlas, pts[i], pts[(i + 1) % n], sw, color);
    }
}

fn draw_circle_fill(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    cx: f32,
    cy: f32,
    rad: f32,
    color: u32,
    segs: usize,
) {
    let step = std::f32::consts::TAU / segs as f32;
    for i in 0..segs {
        let a0 = i as f32 * step;
        let a1 = (i + 1) as f32 * step;
        let p0 = [cx + rad * a0.cos(), cy + rad * a0.sin()];
        let p1 = [cx + rad * a1.cos(), cy + rad * a1.sin()];
        batch.fill_quad(atlas, [[cx, cy], [cx, cy], p0, p1], color);
    }
}

fn draw_circle_stroke(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    cx: f32,
    cy: f32,
    rad: f32,
    stroke_w: f32,
    color: u32,
    segs: usize,
) {
    let sw = stroke_w.max(0.5);
    let step = std::f32::consts::TAU / segs as f32;
    for i in 0..segs {
        let a0 = i as f32 * step;
        let a1 = (i + 1) as f32 * step;
        let p0 = [cx + rad * a0.cos(), cy + rad * a0.sin()];
        let p1 = [cx + rad * a1.cos(), cy + rad * a1.sin()];
        draw_segment(batch, atlas, p0, p1, sw, color);
    }
}

fn draw_segment(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    a: [f32; 2],
    b: [f32; 2],
    width: f32,
    color: u32,
) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.01 {
        return;
    }
    let hw = width * 0.5;
    let nx = -dy / len * hw;
    let ny = dx / len * hw;
    batch.fill_quad(
        atlas,
        [
            [a[0] + nx, a[1] + ny],
            [b[0] + nx, b[1] + ny],
            [b[0] - nx, b[1] - ny],
            [a[0] - nx, a[1] - ny],
        ],
        color,
    );
}
