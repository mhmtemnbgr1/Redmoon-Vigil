//! Merkezi kontrol sistemi: klavye ve oyun kolları (Xbox, PlayStation…) aynı "eylemler" üzerinden.
//!
//! - `Action`: oyunda yapılabilen şeyler (yukarı, onay, geri, duraklat…)
//! - `Bindings`: her eylemin klavye tuşu ve kol tuşu (kullanıcı değiştirebilir, kayda yazılır)
//! - `Device`: bir oyuncunun kullandığı aygıt (klavye ya da belirli bir kol)
//! - `Inputs`: her karede hesaplanan "bu karede basıldı" bilgisi, hem tüm aygıtlar için toplu
//!   (menüler) hem aygıt başına (ortak oyunda kimin bastığını bilmek için)
//!
//! Ok tuşları, Boşluk ve sol çubuk her zaman ek olarak çalışır; böylece tuş ataması bozulsa bile
//! menülerde gezinmek mümkün kalır.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Pause,
    Reroll,
    Skip,
    Banish,
    Dash,
    Special,
}

pub const ACTIONS: [Action; 12] = [
    Action::Up,
    Action::Down,
    Action::Left,
    Action::Right,
    Action::Confirm,
    Action::Back,
    Action::Pause,
    Action::Reroll,
    Action::Skip,
    Action::Banish,
    Action::Dash,
    Action::Special,
];

impl Action {
    pub fn name(self) -> &'static str {
        match self {
            Action::Up => crate::lang::t("Yukarı", "Up"),
            Action::Down => crate::lang::t("Aşağı", "Down"),
            Action::Left => crate::lang::t("Sol", "Left"),
            Action::Right => crate::lang::t("Sağ", "Right"),
            Action::Confirm => crate::lang::t("Onay", "Confirm"),
            Action::Back => crate::lang::t("Geri", "Back"),
            Action::Pause => crate::lang::t("Duraklat", "Pause"),
            Action::Reroll => crate::lang::t("Yenile", "Reroll"),
            Action::Skip => crate::lang::t("Atla", "Skip"),
            Action::Banish => crate::lang::t("Yasakla", "Banish"),
            Action::Dash => crate::lang::t("Atılma", "Dash"),
            Action::Special => crate::lang::t("Özel Güç", "Special"),
        }
    }

    /// Kayıt dosyasındaki kimlik
    pub fn id(self) -> &'static str {
        match self {
            Action::Up => "up",
            Action::Down => "down",
            Action::Left => "left",
            Action::Right => "right",
            Action::Confirm => "confirm",
            Action::Back => "back",
            Action::Pause => "pause",
            Action::Reroll => "reroll",
            Action::Skip => "skip",
            Action::Banish => "banish",
            Action::Dash => "dash",
            Action::Special => "special",
        }
    }

    fn index(self) -> usize {
        ACTIONS.iter().position(|a| *a == self).unwrap_or(0)
    }

    pub fn default_key(self) -> KeyCode {
        match self {
            Action::Up => KeyCode::KeyW,
            Action::Down => KeyCode::KeyS,
            Action::Left => KeyCode::KeyA,
            Action::Right => KeyCode::KeyD,
            Action::Confirm => KeyCode::Enter,
            Action::Back => KeyCode::Escape,
            Action::Pause => KeyCode::Escape,
            Action::Reroll => KeyCode::KeyR,
            Action::Skip => KeyCode::KeyX,
            Action::Banish => KeyCode::KeyB,
            Action::Dash => KeyCode::ShiftLeft,
            Action::Special => KeyCode::KeyE,
        }
    }

    pub fn default_pad(self) -> GamepadButton {
        match self {
            Action::Up => GamepadButton::DPadUp,
            Action::Down => GamepadButton::DPadDown,
            Action::Left => GamepadButton::DPadLeft,
            Action::Right => GamepadButton::DPadRight,
            Action::Confirm => GamepadButton::South,
            Action::Back => GamepadButton::East,
            Action::Pause => GamepadButton::Start,
            Action::Reroll => GamepadButton::North,
            Action::Skip => GamepadButton::West,
            Action::Banish => GamepadButton::RightTrigger,
            Action::Dash => GamepadButton::RightTrigger2,
            Action::Special => GamepadButton::LeftTrigger2,
        }
    }

    /// Her zaman çalışan ek klavye tuşu (atamadan bağımsız)
    fn fixed_key(self) -> Option<KeyCode> {
        match self {
            Action::Up => Some(KeyCode::ArrowUp),
            Action::Down => Some(KeyCode::ArrowDown),
            Action::Left => Some(KeyCode::ArrowLeft),
            Action::Right => Some(KeyCode::ArrowRight),
            Action::Confirm => Some(KeyCode::Space),
            _ => None,
        }
    }
}

// ---------- Tuş adları (kayıt ve ekran için) ----------

/// Atanabilir klavye tuşları
pub const BINDABLE_KEYS: [KeyCode; 62] = [
    KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyF, KeyCode::KeyG,
    KeyCode::KeyH, KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL, KeyCode::KeyM, KeyCode::KeyN,
    KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR, KeyCode::KeyS, KeyCode::KeyT, KeyCode::KeyU,
    KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX, KeyCode::KeyY, KeyCode::KeyZ,
    KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5,
    KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9,
    KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight,
    KeyCode::Space, KeyCode::Enter, KeyCode::Escape, KeyCode::Tab, KeyCode::Backspace,
    KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::AltLeft,
    KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6,
    KeyCode::Numpad0, KeyCode::Numpad1, KeyCode::Numpad2, KeyCode::Numpad3, KeyCode::Numpad4, KeyCode::Numpad5,
];

pub const BINDABLE_PAD: [GamepadButton; 16] = [
    GamepadButton::South, GamepadButton::East, GamepadButton::West, GamepadButton::North,
    GamepadButton::LeftTrigger, GamepadButton::RightTrigger, GamepadButton::LeftTrigger2, GamepadButton::RightTrigger2,
    GamepadButton::Select, GamepadButton::Start, GamepadButton::LeftThumb, GamepadButton::RightThumb,
    GamepadButton::DPadUp, GamepadButton::DPadDown, GamepadButton::DPadLeft, GamepadButton::DPadRight,
];

pub fn key_name(k: KeyCode) -> String {
    let raw = format!("{k:?}");
    match k {
        KeyCode::Space => crate::lang::t("Boşluk", "Space").into(),
        KeyCode::Escape => "Esc".into(),
        KeyCode::Backspace => crate::lang::t("Geri Sil", "Backspace").into(),
        KeyCode::ArrowUp => crate::lang::t("Yukarı Ok", "Up Arrow").into(),
        KeyCode::ArrowDown => crate::lang::t("Aşağı Ok", "Down Arrow").into(),
        KeyCode::ArrowLeft => crate::lang::t("Sol Ok", "Left Arrow").into(),
        KeyCode::ArrowRight => crate::lang::t("Sağ Ok", "Right Arrow").into(),
        KeyCode::ShiftLeft | KeyCode::ShiftRight => "Shift".into(),
        KeyCode::ControlLeft | KeyCode::ControlRight => "Ctrl".into(),
        KeyCode::AltLeft => "Alt".into(),
        _ => raw.trim_start_matches("Key").trim_start_matches("Digit").to_string(),
    }
}

/// Xbox / PlayStation karşılıklarıyla kol tuşu adı
pub fn pad_name(b: GamepadButton) -> String {
    match b {
        GamepadButton::South => crate::lang::t("A / Çarpı", "A / Cross"),
        GamepadButton::East => crate::lang::t("B / Daire", "B / Circle"),
        GamepadButton::West => crate::lang::t("X / Kare", "X / Square"),
        GamepadButton::North => crate::lang::t("Y / Üçgen", "Y / Triangle"),
        GamepadButton::LeftTrigger => "LB / L1",
        GamepadButton::RightTrigger => "RB / R1",
        GamepadButton::LeftTrigger2 => "LT / L2",
        GamepadButton::RightTrigger2 => "RT / R2",
        GamepadButton::Select => "Back / Share",
        GamepadButton::Start => "Start / Options",
        GamepadButton::LeftThumb => crate::lang::t("Sol Çubuk Bas", "Left Stick Press"),
        GamepadButton::RightThumb => crate::lang::t("Sağ Çubuk Bas", "Right Stick Press"),
        GamepadButton::DPadUp => crate::lang::t("Yön Yukarı", "D-pad Up"),
        GamepadButton::DPadDown => crate::lang::t("Yön Aşağı", "D-pad Down"),
        GamepadButton::DPadLeft => crate::lang::t("Yön Sol", "D-pad Left"),
        GamepadButton::DPadRight => crate::lang::t("Yön Sağ", "D-pad Right"),
        _ => "?",
    }
    .into()
}

pub fn parse_key(s: &str) -> Option<KeyCode> {
    BINDABLE_KEYS.iter().copied().find(|k| format!("{k:?}") == s)
}

pub fn parse_pad(s: &str) -> Option<GamepadButton> {
    BINDABLE_PAD.iter().copied().find(|b| format!("{b:?}") == s)
}

// ---------- Atamalar ----------

#[derive(Resource, Clone)]
pub struct Bindings {
    pub keys: [KeyCode; ACTIONS.len()],
    pub pad: [GamepadButton; ACTIONS.len()],
}

impl Default for Bindings {
    fn default() -> Self {
        Self { keys: ACTIONS.map(|a| a.default_key()), pad: ACTIONS.map(|a| a.default_pad()) }
    }
}

impl Bindings {
    pub fn key(&self, a: Action) -> KeyCode {
        self.keys[a.index()]
    }
    pub fn pad(&self, a: Action) -> GamepadButton {
        self.pad[a.index()]
    }
    pub fn set_key(&mut self, a: Action, k: KeyCode) {
        self.keys[a.index()] = k;
    }
    pub fn set_pad(&mut self, a: Action, b: GamepadButton) {
        self.pad[a.index()] = b;
    }

    /// Kayıttaki metin karşılıklarından yükler (bilinmeyenler varsayılan kalır)
    pub fn from_strings(keys: &HashMap<String, String>, pad: &HashMap<String, String>) -> Self {
        let mut b = Self::default();
        for a in ACTIONS {
            if let Some(k) = keys.get(a.id()).and_then(|s| parse_key(s)) {
                b.set_key(a, k);
            }
            if let Some(p) = pad.get(a.id()).and_then(|s| parse_pad(s)) {
                b.set_pad(a, p);
            }
        }
        b
    }
}

// ---------- Aygıtlar ve kare başı girdi ----------

/// Bir oyuncunun kullandığı aygıt
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Device {
    Keyboard,
    Gamepad(Entity),
    /// Otomatik test modundaki bot (numarası ile)
    Bot(u8),
}

/// Bir aygıtta bu karede "yeni basılan" eylemler
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pressed: [bool; ACTIONS.len()],
    /// 1-4 rakam tuşları (sadece klavye)
    pub number: Option<usize>,
}

impl Frame {
    pub fn just(&self, a: Action) -> bool {
        self.pressed[a.index()]
    }
    fn set(&mut self, a: Action) {
        self.pressed[a.index()] = true;
    }
    fn merge(&mut self, o: &Frame) {
        for i in 0..self.pressed.len() {
            self.pressed[i] |= o.pressed[i];
        }
        self.number = self.number.or(o.number);
    }
}

#[derive(Resource, Default)]
pub struct Inputs {
    /// Tüm aygıtların birleşimi (menüler için)
    pub any: Frame,
    /// Aygıt başına (ortak oyunda kimin bastığı)
    pub per_device: Vec<(Device, Frame)>,
}

impl Inputs {
    pub fn just(&self, a: Action) -> bool {
        self.any.just(a)
    }

    pub fn device(&self, d: Device) -> Frame {
        self.per_device.iter().find(|(dev, _)| *dev == d).map(|(_, f)| *f).unwrap_or_default()
    }
}

const STICK_DEADZONE: f32 = 0.25;
/// Menüde çubukla bir adım gitmek için gereken eğim
const STICK_MENU: f32 = 0.6;

/// Bir aygıtın hareket yönü (normalize edilmemiş, en fazla 1 uzunluk)
pub fn move_vector(d: Device, keys: &ButtonInput<KeyCode>, pads: &Query<(Entity, &Gamepad)>, b: &Bindings) -> Vec2 {
    match d {
        Device::Keyboard => {
            let mut v = Vec2::ZERO;
            let held = |a: Action| keys.pressed(b.key(a)) || a.fixed_key().is_some_and(|k| keys.pressed(k));
            if held(Action::Up) {
                v.y += 1.0;
            }
            if held(Action::Down) {
                v.y -= 1.0;
            }
            if held(Action::Left) {
                v.x -= 1.0;
            }
            if held(Action::Right) {
                v.x += 1.0;
            }
            v.normalize_or_zero()
        }
        Device::Gamepad(e) => {
            let Ok((_, pad)) = pads.get(e) else { return Vec2::ZERO };
            let mut v = pad.left_stick();
            if v.length() < STICK_DEADZONE {
                v = Vec2::ZERO;
            }
            let mut d = Vec2::ZERO;
            if pad.pressed(b.pad(Action::Up)) {
                d.y += 1.0;
            }
            if pad.pressed(b.pad(Action::Down)) {
                d.y -= 1.0;
            }
            if pad.pressed(b.pad(Action::Left)) {
                d.x -= 1.0;
            }
            if pad.pressed(b.pad(Action::Right)) {
                d.x += 1.0;
            }
            (v + d).clamp_length_max(1.0)
        }
        Device::Bot(_) => Vec2::ZERO,
    }
}

/// Kolların menü için önceki çubuk yönü (aynı eğimde tekrar tekrar adım atmasın)
#[derive(Resource, Default)]
struct StickMemory(HashMap<Entity, IVec2>);

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Inputs>()
            .init_resource::<StickMemory>()
            .init_resource::<Bindings>()
            .add_systems(PreUpdate, gather.after(bevy::input::InputSystems))
            .add_systems(Update, log_gamepads);
    }
}

/// Kol bağlanınca / ayrılınca ve ilk tuş basışlarında günlüğe yazar (kol sorunlarını teşhis için).
fn log_gamepads(
    mut events: MessageReader<bevy::input::gamepad::GamepadConnectionEvent>,
    mut buttons: MessageReader<bevy::input::gamepad::GamepadButtonChangedEvent>,
    mut logged: Local<u32>,
) {
    for ev in events.read() {
        info!("KOL: {:?} -> {:?}", ev.gamepad, ev.connection);
    }
    for ev in buttons.read() {
        if *logged < 20 && ev.value > 0.5 {
            *logged += 1;
            info!("KOL TUŞ: {:?} {:?}", ev.entity, ev.button);
        }
    }
}

fn gather(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    bindings: Res<Bindings>,
    mut memory: ResMut<StickMemory>,
    mut inputs: ResMut<Inputs>,
) {
    inputs.per_device.clear();

    // Klavye
    let mut kb = Frame::default();
    for a in ACTIONS {
        if keys.just_pressed(bindings.key(a)) || a.fixed_key().is_some_and(|k| keys.just_pressed(k)) {
            kb.set(a);
        }
    }
    const NUMS: [(KeyCode, KeyCode); 5] = [
        (KeyCode::Digit1, KeyCode::Numpad1),
        (KeyCode::Digit2, KeyCode::Numpad2),
        (KeyCode::Digit3, KeyCode::Numpad3),
        (KeyCode::Digit4, KeyCode::Numpad4),
        (KeyCode::Digit5, KeyCode::Numpad5),
    ];
    kb.number = NUMS.iter().position(|(a, b)| keys.just_pressed(*a) || keys.just_pressed(*b));
    inputs.per_device.push((Device::Keyboard, kb));

    // Kollar
    for (e, pad) in &pads {
        let mut f = Frame::default();
        for a in ACTIONS {
            if pad.just_pressed(bindings.pad(a)) {
                f.set(a);
            }
        }
        // Sol çubuk menüde yön tuşu gibi: sadece yeni eğildiğinde bir adım
        let s = pad.left_stick();
        let dir = IVec2::new(
            if s.x > STICK_MENU { 1 } else if s.x < -STICK_MENU { -1 } else { 0 },
            if s.y > STICK_MENU { 1 } else if s.y < -STICK_MENU { -1 } else { 0 },
        );
        let prev = memory.0.insert(e, dir).unwrap_or(IVec2::ZERO);
        if dir.y == 1 && prev.y != 1 {
            f.set(Action::Up);
        }
        if dir.y == -1 && prev.y != -1 {
            f.set(Action::Down);
        }
        if dir.x == -1 && prev.x != -1 {
            f.set(Action::Left);
        }
        if dir.x == 1 && prev.x != 1 {
            f.set(Action::Right);
        }
        inputs.per_device.push((Device::Gamepad(e), f));
    }

    let mut any = Frame::default();
    for (_, f) in &inputs.per_device {
        any.merge(f);
    }
    inputs.any = any;
}

/// Bağlı kolların listesi (bağlanma sırasıyla)
pub fn gamepad_list(pads: &Query<(Entity, &Gamepad)>) -> Vec<Entity> {
    let mut v: Vec<Entity> = pads.iter().map(|(e, _)| e).collect();
    v.sort();
    v
}

pub fn device_name(d: Device, pads: &Query<(Entity, &Gamepad)>) -> String {
    match d {
        Device::Keyboard => crate::lang::t("Klavye", "Keyboard").into(),
        Device::Gamepad(e) => {
            let n = gamepad_list(pads).iter().position(|x| *x == e).map(|i| i + 1).unwrap_or(0);
            format!("{} {n}", crate::lang::t("Kol", "Pad"))
        }
        Device::Bot(n) => format!("Bot {n}"),
    }
}
