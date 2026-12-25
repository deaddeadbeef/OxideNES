use crate::config::{ControllerBindings, InputBindings, KeyboardBindings};
use crate::joypad::{Joypad, JoypadButton};
use gilrs::Button as GilrsButton;
use minifb::Key as MinifbKey;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DirectionalInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AnalogStickState {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl AnalogStickState {
    #[inline]
    fn any_active(self) -> bool {
        self.up || self.down || self.left || self.right
    }

    #[inline]
    fn clear(&mut self) {
        self.up = false;
        self.down = false;
        self.left = false;
        self.right = false;
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct JoypadInputState {
    pub a: bool,
    pub b: bool,
    pub select: bool,
    pub start: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl JoypadInputState {
    pub fn to_mask(self) -> u8 {
        (self.a as u8)
            | ((self.b as u8) << 1)
            | ((self.select as u8) << 2)
            | ((self.start as u8) << 3)
            | ((self.up as u8) << 4)
            | ((self.down as u8) << 5)
            | ((self.left as u8) << 6)
            | ((self.right as u8) << 7)
    }

    pub fn from_mask(mask: u8) -> Self {
        Self {
            a: mask & 0x01 != 0,
            b: mask & 0x02 != 0,
            select: mask & 0x04 != 0,
            start: mask & 0x08 != 0,
            up: mask & 0x10 != 0,
            down: mask & 0x20 != 0,
            left: mask & 0x40 != 0,
            right: mask & 0x80 != 0,
        }
    }

    pub fn merge(&mut self, other: Self) {
        self.a |= other.a;
        self.b |= other.b;
        self.select |= other.select;
        self.start |= other.start;
        self.up |= other.up;
        self.down |= other.down;
        self.left |= other.left;
        self.right |= other.right;
    }

    pub fn apply_to_joypad(self, joypad: &mut Joypad) {
        joypad.set_button_pressed(JoypadButton::A, self.a);
        joypad.set_button_pressed(JoypadButton::B, self.b);
        joypad.set_button_pressed(JoypadButton::Select, self.select);
        joypad.set_button_pressed(JoypadButton::Start, self.start);
        joypad.set_button_pressed(JoypadButton::Up, self.up);
        joypad.set_button_pressed(JoypadButton::Down, self.down);
        joypad.set_button_pressed(JoypadButton::Left, self.left);
        joypad.set_button_pressed(JoypadButton::Right, self.right);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct JoypadInputPair {
    pub p1: JoypadInputState,
    pub p2: JoypadInputState,
}

impl JoypadInputPair {
    pub fn apply_to_joypads(self, joypad1: &mut Joypad, joypad2: &mut Joypad) {
        self.p1.apply_to_joypad(joypad1);
        self.p2.apply_to_joypad(joypad2);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ControllerInputSnapshot<'a> {
    pub pressed_buttons: &'a [&'a str],
    pub dpad: DirectionalInput,
    pub left_stick: DirectionalInput,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HostInputSnapshot<'a> {
    pub pressed_keys: &'a [&'a str],
    pub controller_p1: Option<ControllerInputSnapshot<'a>>,
    pub controller_p2: Option<ControllerInputSnapshot<'a>>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct GilrsControllerInputSnapshot<'a> {
    pub pressed_buttons: &'a [GilrsButton],
    pub dpad: DirectionalInput,
    pub left_stick: DirectionalInput,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct OsHostInputSnapshot<'a> {
    pub pressed_keys: &'a [MinifbKey],
    pub controller_p1: Option<GilrsControllerInputSnapshot<'a>>,
    pub controller_p2: Option<GilrsControllerInputSnapshot<'a>>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PolledControllerInput {
    pub state: JoypadInputState,
    pub left_bumper: bool,
    pub right_bumper: bool,
    pub left_trigger2: bool,
    pub right_trigger2: bool,
    pub left_trigger: bool,
    pub right_trigger: bool,
    pub dpad: DirectionalInput,
    pub left_stick: DirectionalInput,
}

pub fn minifb_key_from_binding_name(name: &str) -> Option<MinifbKey> {
    match name {
        "A" => Some(MinifbKey::A),
        "B" => Some(MinifbKey::B),
        "C" => Some(MinifbKey::C),
        "D" => Some(MinifbKey::D),
        "E" => Some(MinifbKey::E),
        "F" => Some(MinifbKey::F),
        "G" => Some(MinifbKey::G),
        "H" => Some(MinifbKey::H),
        "I" => Some(MinifbKey::I),
        "J" => Some(MinifbKey::J),
        "K" => Some(MinifbKey::K),
        "L" => Some(MinifbKey::L),
        "M" => Some(MinifbKey::M),
        "N" => Some(MinifbKey::N),
        "O" => Some(MinifbKey::O),
        "P" => Some(MinifbKey::P),
        "Q" => Some(MinifbKey::Q),
        "R" => Some(MinifbKey::R),
        "S" => Some(MinifbKey::S),
        "T" => Some(MinifbKey::T),
        "U" => Some(MinifbKey::U),
        "V" => Some(MinifbKey::V),
        "W" => Some(MinifbKey::W),
        "X" => Some(MinifbKey::X),
        "Y" => Some(MinifbKey::Y),
        "Z" => Some(MinifbKey::Z),
        "Up" => Some(MinifbKey::Up),
        "Down" => Some(MinifbKey::Down),
        "Left" => Some(MinifbKey::Left),
        "Right" => Some(MinifbKey::Right),
        "Enter" => Some(MinifbKey::Enter),
        "Space" => Some(MinifbKey::Space),
        "LeftShift" => Some(MinifbKey::LeftShift),
        "RightShift" => Some(MinifbKey::RightShift),
        "LeftCtrl" => Some(MinifbKey::LeftCtrl),
        "RightCtrl" => Some(MinifbKey::RightCtrl),
        "Comma" => Some(MinifbKey::Comma),
        "Period" => Some(MinifbKey::Period),
        "Slash" => Some(MinifbKey::Slash),
        "Semicolon" => Some(MinifbKey::Semicolon),
        "Apostrophe" => Some(MinifbKey::Apostrophe),
        "1" => Some(MinifbKey::Key1),
        "2" => Some(MinifbKey::Key2),
        "3" => Some(MinifbKey::Key3),
        "4" => Some(MinifbKey::Key4),
        "5" => Some(MinifbKey::Key5),
        "6" => Some(MinifbKey::Key6),
        "7" => Some(MinifbKey::Key7),
        "8" => Some(MinifbKey::Key8),
        "9" => Some(MinifbKey::Key9),
        "0" => Some(MinifbKey::Key0),
        "Escape" => Some(MinifbKey::Escape),
        "Tab" => Some(MinifbKey::Tab),
        "Backspace" => Some(MinifbKey::Backspace),
        "Delete" => Some(MinifbKey::Delete),
        "Insert" => Some(MinifbKey::Insert),
        "Home" => Some(MinifbKey::Home),
        "End" => Some(MinifbKey::End),
        "PageUp" => Some(MinifbKey::PageUp),
        "PageDown" => Some(MinifbKey::PageDown),
        "Pause" => Some(MinifbKey::Pause),
        "Menu" => Some(MinifbKey::Menu),
        "F1" => Some(MinifbKey::F1),
        "F2" => Some(MinifbKey::F2),
        "F3" => Some(MinifbKey::F3),
        "F4" => Some(MinifbKey::F4),
        "F5" => Some(MinifbKey::F5),
        "F6" => Some(MinifbKey::F6),
        "F7" => Some(MinifbKey::F7),
        "F8" => Some(MinifbKey::F8),
        "F9" => Some(MinifbKey::F9),
        "F10" => Some(MinifbKey::F10),
        "F11" => Some(MinifbKey::F11),
        "F12" => Some(MinifbKey::F12),
        "F13" => Some(MinifbKey::F13),
        "F14" => Some(MinifbKey::F14),
        "F15" => Some(MinifbKey::F15),
        "CapsLock" => Some(MinifbKey::CapsLock),
        "NumLock" => Some(MinifbKey::NumLock),
        "ScrollLock" => Some(MinifbKey::ScrollLock),
        "NumPad0" => Some(MinifbKey::NumPad0),
        "NumPad1" => Some(MinifbKey::NumPad1),
        "NumPad2" => Some(MinifbKey::NumPad2),
        "NumPad3" => Some(MinifbKey::NumPad3),
        "NumPad4" => Some(MinifbKey::NumPad4),
        "NumPad5" => Some(MinifbKey::NumPad5),
        "NumPad6" => Some(MinifbKey::NumPad6),
        "NumPad7" => Some(MinifbKey::NumPad7),
        "NumPad8" => Some(MinifbKey::NumPad8),
        "NumPad9" => Some(MinifbKey::NumPad9),
        "NumPadDot" => Some(MinifbKey::NumPadDot),
        "NumPadSlash" => Some(MinifbKey::NumPadSlash),
        "NumPadAsterisk" => Some(MinifbKey::NumPadAsterisk),
        "NumPadMinus" => Some(MinifbKey::NumPadMinus),
        "NumPadPlus" => Some(MinifbKey::NumPadPlus),
        "NumPadEnter" => Some(MinifbKey::NumPadEnter),
        "LeftAlt" => Some(MinifbKey::LeftAlt),
        "RightAlt" => Some(MinifbKey::RightAlt),
        "LeftSuper" => Some(MinifbKey::LeftSuper),
        "RightSuper" => Some(MinifbKey::RightSuper),
        "Backquote" => Some(MinifbKey::Backquote),
        "Backslash" => Some(MinifbKey::Backslash),
        "Equal" => Some(MinifbKey::Equal),
        "Minus" => Some(MinifbKey::Minus),
        "LeftBracket" => Some(MinifbKey::LeftBracket),
        "RightBracket" => Some(MinifbKey::RightBracket),
        _ => None,
    }
}

pub fn gilrs_button_from_binding_name(name: &str) -> Option<GilrsButton> {
    match name {
        "South" => Some(GilrsButton::South),
        "East" => Some(GilrsButton::East),
        "North" => Some(GilrsButton::North),
        "West" => Some(GilrsButton::West),
        "Start" => Some(GilrsButton::Start),
        "Select" => Some(GilrsButton::Select),
        "Mode" => Some(GilrsButton::Mode),
        "LeftTrigger" => Some(GilrsButton::LeftTrigger),
        "RightTrigger" => Some(GilrsButton::RightTrigger),
        "LeftTrigger2" => Some(GilrsButton::LeftTrigger2),
        "RightTrigger2" => Some(GilrsButton::RightTrigger2),
        "LeftThumb" => Some(GilrsButton::LeftThumb),
        "RightThumb" => Some(GilrsButton::RightThumb),
        "DPadUp" => Some(GilrsButton::DPadUp),
        "DPadDown" => Some(GilrsButton::DPadDown),
        "DPadLeft" => Some(GilrsButton::DPadLeft),
        "DPadRight" => Some(GilrsButton::DPadRight),
        _ => None,
    }
}

pub fn keyboard_state_from_bindings<F>(
    bindings: &KeyboardBindings,
    mut pressed_key: F,
    turbo_active: bool,
) -> JoypadInputState
where
    F: FnMut(&str) -> bool,
{
    let mut state = JoypadInputState {
        a: pressed_key(&bindings.a),
        b: pressed_key(&bindings.b),
        select: pressed_key(&bindings.select),
        start: pressed_key(&bindings.start),
        up: pressed_key(&bindings.up),
        down: pressed_key(&bindings.down),
        left: pressed_key(&bindings.left),
        right: pressed_key(&bindings.right),
    };

    if turbo_active && pressed_key(&bindings.turbo_a) {
        state.a = true;
    }
    if turbo_active && pressed_key(&bindings.turbo_b) {
        state.b = true;
    }

    state
}

pub fn keyboard_pair_from_bindings<F>(
    bindings: &InputBindings,
    mut pressed_key: F,
    turbo_active: bool,
) -> JoypadInputPair
where
    F: FnMut(&str) -> bool,
{
    JoypadInputPair {
        p1: keyboard_state_from_bindings(
            &bindings.keyboard_p1,
            |name| pressed_key(name),
            turbo_active,
        ),
        p2: keyboard_state_from_bindings(
            &bindings.keyboard_p2,
            |name| pressed_key(name),
            turbo_active,
        ),
    }
}

pub fn keyboard_pair_from_minifb_keys<F>(
    bindings: &InputBindings,
    mut is_key_pressed: F,
    turbo_active: bool,
) -> JoypadInputPair
where
    F: FnMut(MinifbKey) -> bool,
{
    keyboard_pair_from_bindings(
        bindings,
        |name| minifb_key_from_binding_name(name).is_some_and(&mut is_key_pressed),
        turbo_active,
    )
}

pub fn controller_state_from_bindings<F>(
    bindings: &ControllerBindings,
    mut pressed_button: F,
    dpad: DirectionalInput,
    left_stick: DirectionalInput,
    turbo_active: bool,
) -> JoypadInputState
where
    F: FnMut(&str) -> bool,
{
    let mut state = JoypadInputState {
        a: pressed_button(&bindings.a),
        b: pressed_button(&bindings.b),
        select: pressed_button(&bindings.select),
        start: pressed_button(&bindings.start),
        up: dpad.up || left_stick.up,
        down: dpad.down || left_stick.down,
        left: dpad.left || left_stick.left,
        right: dpad.right || left_stick.right,
    };

    if turbo_active && pressed_button(&bindings.turbo_a) {
        state.a = true;
    }
    if turbo_active && pressed_button(&bindings.turbo_b) {
        state.b = true;
    }

    state
}

pub fn controller_state_from_gilrs_buttons<F>(
    bindings: &ControllerBindings,
    mut is_button_pressed: F,
    dpad: DirectionalInput,
    left_stick: DirectionalInput,
    turbo_active: bool,
) -> JoypadInputState
where
    F: FnMut(GilrsButton) -> bool,
{
    controller_state_from_bindings(
        bindings,
        |name| gilrs_button_from_binding_name(name).is_some_and(&mut is_button_pressed),
        dpad,
        left_stick,
        turbo_active,
    )
}

/// Convert analog stick state to NES D-pad directions with circular deadzone,
/// cardinal snapping, diagonal gating, and release hysteresis.
pub fn analog_stick_to_dpad(
    stick_x: f32,
    stick_y: f32,
    deadzone: f32,
    prev_state: &mut AnalogStickState,
) -> DirectionalInput {
    let magnitude = (stick_x * stick_x + stick_y * stick_y).sqrt();

    let active_deadzone = if prev_state.any_active() {
        (deadzone * 0.75).max(0.05)
    } else {
        deadzone
    };

    if magnitude < active_deadzone {
        prev_state.clear();
        return DirectionalInput::default();
    }

    let nx = stick_x / magnitude;
    let ny = stick_y / magnitude;

    let angle = ny.atan2(nx).to_degrees();
    let angle = if angle < 0.0 { angle + 360.0 } else { angle };
    let push_strength = ((magnitude - active_deadzone) / (1.0 - active_deadzone)).min(1.0);

    let cardinal_half_angle = 35.0_f32;
    let diagonal_min_strength = 0.70_f32;

    let angle_dist = |target: f32| -> f32 {
        let d = (angle - target).abs();
        if d > 180.0 {
            360.0 - d
        } else {
            d
        }
    };

    let dist_right = angle_dist(0.0);
    let dist_up = angle_dist(90.0);
    let dist_left = angle_dist(180.0);
    let dist_down = angle_dist(270.0);

    let min_dist = dist_right.min(dist_up).min(dist_left).min(dist_down);
    let mut state = DirectionalInput::default();

    if min_dist <= cardinal_half_angle {
        if min_dist == dist_right {
            state.right = true;
        } else if min_dist == dist_up {
            state.up = true;
        } else if min_dist == dist_left {
            state.left = true;
        } else {
            state.down = true;
        }
    } else if push_strength >= diagonal_min_strength {
        if angle > 0.0 && angle < 90.0 {
            state.right = true;
            state.up = true;
        } else if angle > 90.0 && angle < 180.0 {
            state.left = true;
            state.up = true;
        } else if angle > 180.0 && angle < 270.0 {
            state.left = true;
            state.down = true;
        } else {
            state.right = true;
            state.down = true;
        }
    } else if min_dist == dist_right {
        state.right = true;
    } else if min_dist == dist_up {
        state.up = true;
    } else if min_dist == dist_left {
        state.left = true;
    } else {
        state.down = true;
    }

    if state.up && state.down {
        state.up = false;
        state.down = false;
    }
    if state.left && state.right {
        state.left = false;
        state.right = false;
    }

    prev_state.up = state.up;
    prev_state.down = state.down;
    prev_state.left = state.left;
    prev_state.right = state.right;

    state
}

pub fn is_controller_button_bound(bindings: &ControllerBindings, target: GilrsButton) -> bool {
    [
        bindings.a.as_str(),
        bindings.b.as_str(),
        bindings.turbo_a.as_str(),
        bindings.turbo_b.as_str(),
        bindings.start.as_str(),
        bindings.select.as_str(),
    ]
    .iter()
    .any(|name| gilrs_button_from_binding_name(name) == Some(target))
}

pub fn unbound_controller_shoulders<F>(
    bindings: &ControllerBindings,
    mut is_button_pressed: F,
) -> (bool, bool, bool, bool)
where
    F: FnMut(GilrsButton) -> bool,
{
    let l1 = !is_controller_button_bound(bindings, GilrsButton::LeftTrigger)
        && is_button_pressed(GilrsButton::LeftTrigger);
    let r1 = !is_controller_button_bound(bindings, GilrsButton::RightTrigger)
        && is_button_pressed(GilrsButton::RightTrigger);
    let l2 = !is_controller_button_bound(bindings, GilrsButton::LeftTrigger2)
        && is_button_pressed(GilrsButton::LeftTrigger2);
    let r2 = !is_controller_button_bound(bindings, GilrsButton::RightTrigger2)
        && is_button_pressed(GilrsButton::RightTrigger2);
    (l1, r1, l2, r2)
}

#[inline]
pub fn apply_analog_trigger_axes(
    left_z: f32,
    right_z: f32,
    unbound_lt2: bool,
    unbound_rt2: bool,
    l2: &mut bool,
    r2: &mut bool,
) {
    if unbound_lt2 && left_z > 0.45 {
        *l2 = true;
    }
    if unbound_rt2 && right_z > 0.45 {
        *r2 = true;
    }
}

pub fn unbound_controller_lr_triggers<F>(
    bindings: &ControllerBindings,
    is_button_pressed: F,
) -> (bool, bool)
where
    F: FnMut(GilrsButton) -> bool,
{
    let (l1, r1, l2, r2) = unbound_controller_shoulders(bindings, is_button_pressed);
    (l1 || l2, r1 || r2)
}

pub fn controller_state_from_gilrs_poll<F>(
    bindings: &ControllerBindings,
    mut is_button_pressed: F,
    left_stick_x: f32,
    left_stick_y: f32,
    prev_left_stick: &mut AnalogStickState,
    turbo_active: bool,
) -> PolledControllerInput
where
    F: FnMut(GilrsButton) -> bool,
{
    let dpad = DirectionalInput {
        up: is_button_pressed(GilrsButton::DPadUp),
        down: is_button_pressed(GilrsButton::DPadDown),
        left: is_button_pressed(GilrsButton::DPadLeft),
        right: is_button_pressed(GilrsButton::DPadRight),
    };
    let left_stick = analog_stick_to_dpad(
        left_stick_x,
        left_stick_y,
        bindings.deadzone,
        prev_left_stick,
    );
    let state = controller_state_from_gilrs_buttons(
        bindings,
        &mut is_button_pressed,
        dpad,
        left_stick,
        turbo_active,
    );
    let (left_bumper, right_bumper, left_trigger2, right_trigger2) =
        unbound_controller_shoulders(bindings, &mut is_button_pressed);

    PolledControllerInput {
        state,
        left_bumper,
        right_bumper,
        left_trigger2,
        right_trigger2,
        left_trigger: left_bumper || left_trigger2,
        right_trigger: right_bumper || right_trigger2,
        dpad,
        left_stick,
    }
}

pub fn host_input_pair_from_snapshot(
    bindings: &InputBindings,
    snapshot: HostInputSnapshot<'_>,
    turbo_active: bool,
) -> JoypadInputPair {
    let mut pair = keyboard_pair_from_bindings(
        bindings,
        |key| snapshot.pressed_keys.contains(&key),
        turbo_active,
    );

    if let Some(controller) = snapshot.controller_p1 {
        pair.p1.merge(controller_state_from_bindings(
            &bindings.controller_p1,
            |button| controller.pressed_buttons.contains(&button),
            controller.dpad,
            controller.left_stick,
            turbo_active,
        ));
    }

    if let Some(controller) = snapshot.controller_p2 {
        pair.p2.merge(controller_state_from_bindings(
            &bindings.controller_p2,
            |button| controller.pressed_buttons.contains(&button),
            controller.dpad,
            controller.left_stick,
            turbo_active,
        ));
    }

    pair
}

pub fn host_input_pair_from_os_snapshot(
    bindings: &InputBindings,
    snapshot: OsHostInputSnapshot<'_>,
    turbo_active: bool,
) -> JoypadInputPair {
    let mut pair = keyboard_pair_from_minifb_keys(
        bindings,
        |key| snapshot.pressed_keys.contains(&key),
        turbo_active,
    );

    if let Some(controller) = snapshot.controller_p1 {
        pair.p1.merge(controller_state_from_gilrs_buttons(
            &bindings.controller_p1,
            |button| controller.pressed_buttons.contains(&button),
            controller.dpad,
            controller.left_stick,
            turbo_active,
        ));
    }

    if let Some(controller) = snapshot.controller_p2 {
        pair.p2.merge(controller_state_from_gilrs_buttons(
            &bindings.controller_p2,
            |button| controller.pressed_buttons.contains(&button),
            controller.dpad,
            controller.left_stick,
            turbo_active,
        ));
    }

    pair
}

pub fn is_p1_bound_key(kb_p1: &KeyboardBindings, target: MinifbKey) -> bool {
    [
        kb_p1.up.as_str(),
        kb_p1.down.as_str(),
        kb_p1.left.as_str(),
        kb_p1.right.as_str(),
        kb_p1.a.as_str(),
        kb_p1.b.as_str(),
        kb_p1.start.as_str(),
        kb_p1.select.as_str(),
        kb_p1.turbo_a.as_str(),
        kb_p1.turbo_b.as_str(),
    ]
    .iter()
    .any(|name| minifb_key_from_binding_name(name) == Some(target))
}

pub fn has_p2_action_pressed(p2: &JoypadInputState) -> bool {
    p2.a || p2.b || p2.start || p2.select
}

pub fn apply_single_player_arrow_fallback(
    pair: &mut JoypadInputPair,
    bindings: &InputBindings,
    arrows: DirectionalInput,
    p2_keyboard_active: &mut bool,
    netplay_connected: bool,
) {
    if has_p2_action_pressed(&pair.p2) {
        *p2_keyboard_active = true;
    }
    if *p2_keyboard_active || netplay_connected {
        return;
    }

    let dirs = [
        (
            arrows.up,
            MinifbKey::Up,
            &mut pair.p1.up,
            &mut pair.p2.up,
            bindings.keyboard_p2.up.as_str(),
        ),
        (
            arrows.down,
            MinifbKey::Down,
            &mut pair.p1.down,
            &mut pair.p2.down,
            bindings.keyboard_p2.down.as_str(),
        ),
        (
            arrows.left,
            MinifbKey::Left,
            &mut pair.p1.left,
            &mut pair.p2.left,
            bindings.keyboard_p2.left.as_str(),
        ),
        (
            arrows.right,
            MinifbKey::Right,
            &mut pair.p1.right,
            &mut pair.p2.right,
            bindings.keyboard_p2.right.as_str(),
        ),
    ];

    for (pressed, key, p1_field, p2_field, p2_bind) in dirs {
        if pressed && !is_p1_bound_key(&bindings.keyboard_p1, key) {
            *p1_field = true;
            if minifb_key_from_binding_name(p2_bind) == Some(key) {
                *p2_field = false;
            }
        }
    }
}

pub fn format_controller_button_label(name: &str) -> &str {
    match name {
        "South" => "SOUTH (A/B)",
        "East" => "EAST (B/A)",
        "West" => "WEST (X/Y)",
        "North" => "NORTH (Y/X)",
        "Start" => "START",
        "Select" => "SELECT",
        "Mode" => "HOME",
        "LeftTrigger" => "L1 / LB",
        "RightTrigger" => "R1 / RB",
        "LeftTrigger2" => "L2 / LT",
        "RightTrigger2" => "R2 / RT",
        "LeftThumb" => "L-STICK",
        "RightThumb" => "R-STICK",
        "DPadUp" => "D-UP",
        "DPadDown" => "D-DOWN",
        "DPadLeft" => "D-LEFT",
        "DPadRight" => "D-RIGHT",
        _ => name,
    }
}

#[inline]
fn set_key_bit(bits: &mut [u64; 4], key: MinifbKey) {
    let idx = key as usize;
    if idx < 256 {
        bits[idx >> 6] |= 1u64 << (idx & 63);
    }
}

#[inline]
fn has_key_bit(bits: &[u64; 4], key: MinifbKey) -> bool {
    let idx = key as usize;
    idx < 256 && (bits[idx >> 6] & (1u64 << (idx & 63))) != 0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompiledKeyboardBindings {
    pub a: Option<MinifbKey>,
    pub b: Option<MinifbKey>,
    pub select: Option<MinifbKey>,
    pub start: Option<MinifbKey>,
    pub up: Option<MinifbKey>,
    pub down: Option<MinifbKey>,
    pub left: Option<MinifbKey>,
    pub right: Option<MinifbKey>,
    pub turbo_a: Option<MinifbKey>,
    pub turbo_b: Option<MinifbKey>,
    pub bound_bits: [u64; 4],
}

impl CompiledKeyboardBindings {
    pub fn from_bindings(bindings: &KeyboardBindings) -> Self {
        let a = minifb_key_from_binding_name(&bindings.a);
        let b = minifb_key_from_binding_name(&bindings.b);
        let select = minifb_key_from_binding_name(&bindings.select);
        let start = minifb_key_from_binding_name(&bindings.start);
        let up = minifb_key_from_binding_name(&bindings.up);
        let down = minifb_key_from_binding_name(&bindings.down);
        let left = minifb_key_from_binding_name(&bindings.left);
        let right = minifb_key_from_binding_name(&bindings.right);
        let turbo_a = minifb_key_from_binding_name(&bindings.turbo_a);
        let turbo_b = minifb_key_from_binding_name(&bindings.turbo_b);
        let mut bound_bits = [0u64; 4];
        for key in [a, b, select, start, up, down, left, right, turbo_a, turbo_b]
            .into_iter()
            .flatten()
        {
            set_key_bit(&mut bound_bits, key);
        }
        Self {
            a,
            b,
            select,
            start,
            up,
            down,
            left,
            right,
            turbo_a,
            turbo_b,
            bound_bits,
        }
    }

    #[inline]
    pub fn is_bound(&self, key: MinifbKey) -> bool {
        has_key_bit(&self.bound_bits, key)
    }

    #[inline]
    pub fn state_with<F: FnMut(MinifbKey) -> bool>(
        &self,
        mut is_key_pressed: F,
        turbo_active: bool,
    ) -> JoypadInputState {
        let mut state = JoypadInputState {
            a: self.a.is_some_and(&mut is_key_pressed),
            b: self.b.is_some_and(&mut is_key_pressed),
            select: self.select.is_some_and(&mut is_key_pressed),
            start: self.start.is_some_and(&mut is_key_pressed),
            up: self.up.is_some_and(&mut is_key_pressed),
            down: self.down.is_some_and(&mut is_key_pressed),
            left: self.left.is_some_and(&mut is_key_pressed),
            right: self.right.is_some_and(&mut is_key_pressed),
        };
        if turbo_active && self.turbo_a.is_some_and(&mut is_key_pressed) {
            state.a = true;
        }
        if turbo_active && self.turbo_b.is_some_and(&mut is_key_pressed) {
            state.b = true;
        }
        state
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompiledControllerBindings {
    pub a: Option<GilrsButton>,
    pub b: Option<GilrsButton>,
    pub select: Option<GilrsButton>,
    pub start: Option<GilrsButton>,
    pub turbo_a: Option<GilrsButton>,
    pub turbo_b: Option<GilrsButton>,
    pub deadzone: f32,
    pub unbound_lt: bool,
    pub unbound_lt2: bool,
    pub unbound_rt: bool,
    pub unbound_rt2: bool,
    pub unbound_r3: bool,
}

impl CompiledControllerBindings {
    pub fn from_bindings(bindings: &ControllerBindings) -> Self {
        let a = gilrs_button_from_binding_name(&bindings.a);
        let b = gilrs_button_from_binding_name(&bindings.b);
        let select = gilrs_button_from_binding_name(&bindings.select);
        let start = gilrs_button_from_binding_name(&bindings.start);
        let turbo_a = gilrs_button_from_binding_name(&bindings.turbo_a);
        let turbo_b = gilrs_button_from_binding_name(&bindings.turbo_b);
        let all = [a, b, select, start, turbo_a, turbo_b];
        let is_unbound = |target: GilrsButton| !all.contains(&Some(target));
        Self {
            a,
            b,
            select,
            start,
            turbo_a,
            turbo_b,
            deadzone: bindings.deadzone,
            unbound_lt: is_unbound(GilrsButton::LeftTrigger),
            unbound_lt2: is_unbound(GilrsButton::LeftTrigger2),
            unbound_rt: is_unbound(GilrsButton::RightTrigger),
            unbound_rt2: is_unbound(GilrsButton::RightTrigger2),
            unbound_r3: is_unbound(GilrsButton::RightThumb),
        }
    }

    #[inline]
    pub fn poll<F: FnMut(GilrsButton) -> bool>(
        &self,
        mut is_button_pressed: F,
        left_stick_x: f32,
        left_stick_y: f32,
        prev_left_stick: &mut AnalogStickState,
        turbo_active: bool,
    ) -> PolledControllerInput {
        let dpad = DirectionalInput {
            up: is_button_pressed(GilrsButton::DPadUp),
            down: is_button_pressed(GilrsButton::DPadDown),
            left: is_button_pressed(GilrsButton::DPadLeft),
            right: is_button_pressed(GilrsButton::DPadRight),
        };
        let left_stick =
            analog_stick_to_dpad(left_stick_x, left_stick_y, self.deadzone, prev_left_stick);
        let mut state = JoypadInputState {
            a: self.a.is_some_and(&mut is_button_pressed),
            b: self.b.is_some_and(&mut is_button_pressed),
            select: self.select.is_some_and(&mut is_button_pressed),
            start: self.start.is_some_and(&mut is_button_pressed),
            up: dpad.up || left_stick.up,
            down: dpad.down || left_stick.down,
            left: dpad.left || left_stick.left,
            right: dpad.right || left_stick.right,
        };
        if turbo_active && self.turbo_a.is_some_and(&mut is_button_pressed) {
            state.a = true;
        }
        if turbo_active && self.turbo_b.is_some_and(&mut is_button_pressed) {
            state.b = true;
        }
        let left_bumper = self.unbound_lt && is_button_pressed(GilrsButton::LeftTrigger);
        let right_bumper = self.unbound_rt && is_button_pressed(GilrsButton::RightTrigger);
        let left_trigger2 = self.unbound_lt2 && is_button_pressed(GilrsButton::LeftTrigger2);
        let right_trigger2 = self.unbound_rt2 && is_button_pressed(GilrsButton::RightTrigger2);
        PolledControllerInput {
            state,
            left_bumper,
            right_bumper,
            left_trigger2,
            right_trigger2,
            left_trigger: left_bumper || left_trigger2,
            right_trigger: right_bumper || right_trigger2,
            dpad,
            left_stick,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompiledInputBindings {
    pub keyboard_p1: CompiledKeyboardBindings,
    pub keyboard_p2: CompiledKeyboardBindings,
    pub any_keyboard_bits: [u64; 4],
    pub controller_p1: CompiledControllerBindings,
    pub controller_p2: CompiledControllerBindings,
}

impl CompiledInputBindings {
    pub fn from_bindings(bindings: &InputBindings) -> Self {
        let keyboard_p1 = CompiledKeyboardBindings::from_bindings(&bindings.keyboard_p1);
        let keyboard_p2 = CompiledKeyboardBindings::from_bindings(&bindings.keyboard_p2);
        let any_keyboard_bits = [
            keyboard_p1.bound_bits[0] | keyboard_p2.bound_bits[0],
            keyboard_p1.bound_bits[1] | keyboard_p2.bound_bits[1],
            keyboard_p1.bound_bits[2] | keyboard_p2.bound_bits[2],
            keyboard_p1.bound_bits[3] | keyboard_p2.bound_bits[3],
        ];
        Self {
            keyboard_p1,
            keyboard_p2,
            any_keyboard_bits,
            controller_p1: CompiledControllerBindings::from_bindings(&bindings.controller_p1),
            controller_p2: CompiledControllerBindings::from_bindings(&bindings.controller_p2),
        }
    }

    #[inline]
    pub fn is_key_bound_any(&self, key: MinifbKey) -> bool {
        has_key_bit(&self.any_keyboard_bits, key)
    }

    #[inline]
    pub fn keyboard_pair<F: FnMut(MinifbKey) -> bool>(
        &self,
        mut is_key_pressed: F,
        turbo_active: bool,
    ) -> JoypadInputPair {
        JoypadInputPair {
            p1: self
                .keyboard_p1
                .state_with(&mut is_key_pressed, turbo_active),
            p2: self
                .keyboard_p2
                .state_with(&mut is_key_pressed, turbo_active),
        }
    }

    #[inline]
    pub fn apply_arrow_fallback(
        &self,
        pair: &mut JoypadInputPair,
        arrows: DirectionalInput,
        p2_keyboard_active: &mut bool,
        netplay_connected: bool,
    ) {
        if has_p2_action_pressed(&pair.p2) {
            *p2_keyboard_active = true;
        }
        if *p2_keyboard_active || netplay_connected {
            return;
        }

        let dirs = [
            (
                arrows.up,
                MinifbKey::Up,
                &mut pair.p1.up,
                &mut pair.p2.up,
                self.keyboard_p2.up,
            ),
            (
                arrows.down,
                MinifbKey::Down,
                &mut pair.p1.down,
                &mut pair.p2.down,
                self.keyboard_p2.down,
            ),
            (
                arrows.left,
                MinifbKey::Left,
                &mut pair.p1.left,
                &mut pair.p2.left,
                self.keyboard_p2.left,
            ),
            (
                arrows.right,
                MinifbKey::Right,
                &mut pair.p1.right,
                &mut pair.p2.right,
                self.keyboard_p2.right,
            ),
        ];

        for (pressed, key, p1_field, p2_field, p2_bind) in dirs {
            if pressed && !self.keyboard_p1.is_bound(key) {
                *p1_field = true;
                if p2_bind == Some(key) {
                    *p2_field = false;
                }
            }
        }
    }

    #[inline]
    pub fn poll_controller<F: FnMut(GilrsButton) -> bool>(
        &self,
        player_two: bool,
        is_button_pressed: F,
        left_stick_x: f32,
        left_stick_y: f32,
        prev_left_stick: &mut AnalogStickState,
        turbo_active: bool,
    ) -> PolledControllerInput {
        let ctrl = if player_two {
            &self.controller_p2
        } else {
            &self.controller_p1
        };
        ctrl.poll(
            is_button_pressed,
            left_stick_x,
            left_stick_y,
            prev_left_stick,
            turbo_active,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_player_arrow_fallback_drives_p1_without_ghosting_p2() {
        let bindings = InputBindings::default();
        let mut p2_active = false;
        let mut pair = JoypadInputPair {
            p1: JoypadInputState::default(),
            p2: JoypadInputState {
                left: true,
                right: false,
                ..Default::default()
            },
        };
        let arrows = DirectionalInput {
            left: true,
            ..Default::default()
        };
        apply_single_player_arrow_fallback(&mut pair, &bindings, arrows, &mut p2_active, false);
        assert!(pair.p1.left);
        assert!(!pair.p2.left);
        assert!(!p2_active);
    }

    #[test]
    fn single_player_arrow_fallback_respects_custom_p1_binding() {
        let mut bindings = InputBindings::default();
        bindings.keyboard_p1.a = "Up".to_string();
        let mut p2_active = false;
        let mut pair = JoypadInputPair::default();
        let arrows = DirectionalInput {
            up: true,
            down: true,
            ..Default::default()
        };
        apply_single_player_arrow_fallback(&mut pair, &bindings, arrows, &mut p2_active, false);
        assert!(!pair.p1.up);
        assert!(pair.p1.down);

        // Remapping a P1 d-pad binding (down = Up) also prevents Arrow Up from setting p1.up.
        let mut remap_dpad = InputBindings::default();
        remap_dpad.keyboard_p1.down = "Up".to_string();
        let mut pair_dpad = JoypadInputPair::default();
        apply_single_player_arrow_fallback(
            &mut pair_dpad,
            &remap_dpad,
            DirectionalInput {
                up: true,
                ..Default::default()
            },
            &mut p2_active,
            false,
        );
        assert!(!pair_dpad.p1.up);
    }

    #[test]
    fn single_player_arrow_fallback_hands_arrows_to_p2_after_p2_action() {
        let bindings = InputBindings::default();
        let mut p2_active = false;
        let mut pair = JoypadInputPair {
            p1: JoypadInputState::default(),
            p2: JoypadInputState {
                a: true,
                right: true,
                ..Default::default()
            },
        };
        let arrows = DirectionalInput {
            right: true,
            ..Default::default()
        };
        apply_single_player_arrow_fallback(&mut pair, &bindings, arrows, &mut p2_active, false);
        assert!(p2_active);
        assert!(!pair.p1.right);
        assert!(pair.p2.right);

        // Next frame: latched P2 stays owner of Arrow keys.
        let mut pair2 = JoypadInputPair {
            p1: JoypadInputState::default(),
            p2: JoypadInputState {
                left: true,
                ..Default::default()
            },
        };
        let arrows2 = DirectionalInput {
            left: true,
            ..Default::default()
        };
        apply_single_player_arrow_fallback(&mut pair2, &bindings, arrows2, &mut p2_active, false);
        assert!(!pair2.p1.left);
        assert!(pair2.p2.left);
    }

    #[test]
    fn format_controller_button_label_shows_dual_face_legends() {
        assert_eq!(format_controller_button_label("South"), "SOUTH (A/B)");
        assert_eq!(format_controller_button_label("East"), "EAST (B/A)");
        assert_eq!(format_controller_button_label("West"), "WEST (X/Y)");
        assert_eq!(format_controller_button_label("North"), "NORTH (Y/X)");
    }

    #[test]
    fn compiled_input_bindings_matches_string_helpers() {
        let mut bindings = InputBindings::default();
        bindings.keyboard_p1.a = "L".to_string();
        bindings.keyboard_p1.down = "Up".to_string();
        bindings.keyboard_p2.turbo_a = "R".to_string();
        bindings.controller_p1.a = "LeftTrigger".to_string();
        let compiled = CompiledInputBindings::from_bindings(&bindings);

        for key in [
            MinifbKey::L,
            MinifbKey::R,
            MinifbKey::Up,
            MinifbKey::Down,
            MinifbKey::Backspace,
            MinifbKey::Minus,
            MinifbKey::Equal,
            MinifbKey::F2,
            MinifbKey::Key1,
        ] {
            let expected = [
                bindings.keyboard_p1.up.as_str(),
                bindings.keyboard_p1.down.as_str(),
                bindings.keyboard_p1.left.as_str(),
                bindings.keyboard_p1.right.as_str(),
                bindings.keyboard_p1.a.as_str(),
                bindings.keyboard_p1.b.as_str(),
                bindings.keyboard_p1.start.as_str(),
                bindings.keyboard_p1.select.as_str(),
                bindings.keyboard_p1.turbo_a.as_str(),
                bindings.keyboard_p1.turbo_b.as_str(),
                bindings.keyboard_p2.up.as_str(),
                bindings.keyboard_p2.down.as_str(),
                bindings.keyboard_p2.left.as_str(),
                bindings.keyboard_p2.right.as_str(),
                bindings.keyboard_p2.a.as_str(),
                bindings.keyboard_p2.b.as_str(),
                bindings.keyboard_p2.start.as_str(),
                bindings.keyboard_p2.select.as_str(),
                bindings.keyboard_p2.turbo_a.as_str(),
                bindings.keyboard_p2.turbo_b.as_str(),
            ]
            .iter()
            .any(|name| minifb_key_from_binding_name(name) == Some(key));
            assert_eq!(compiled.is_key_bound_any(key), expected);
        }

        let is_down = |k: MinifbKey| matches!(k, MinifbKey::L | MinifbKey::R | MinifbKey::Left);
        for turbo in [false, true] {
            assert_eq!(
                compiled.keyboard_pair(is_down, turbo),
                keyboard_pair_from_minifb_keys(&bindings, is_down, turbo)
            );
        }

        let arrows = DirectionalInput {
            up: true,
            down: true,
            left: true,
            right: false,
        };
        let mut pair_ref = keyboard_pair_from_minifb_keys(&bindings, is_down, false);
        let mut pair_fast = pair_ref;
        let mut p2_ref = false;
        let mut p2_fast = false;
        apply_single_player_arrow_fallback(&mut pair_ref, &bindings, arrows, &mut p2_ref, false);
        compiled.apply_arrow_fallback(&mut pair_fast, arrows, &mut p2_fast, false);
        assert_eq!(pair_fast, pair_ref);
        assert_eq!(p2_fast, p2_ref);

        let is_btn = |b: GilrsButton| {
            matches!(
                b,
                GilrsButton::LeftTrigger | GilrsButton::RightTrigger | GilrsButton::DPadLeft
            )
        };
        let mut s_ref = AnalogStickState::default();
        let mut s_fast = AnalogStickState::default();
        let ref_poll = controller_state_from_gilrs_poll(
            &bindings.controller_p1,
            is_btn,
            0.0,
            0.0,
            &mut s_ref,
            true,
        );
        let fast_poll = compiled.poll_controller(false, is_btn, 0.0, 0.0, &mut s_fast, true);
        assert_eq!(fast_poll, ref_poll);
        assert_eq!(s_fast, s_ref);
    }

    #[test]
    fn compiled_controller_bindings_tracks_unbound_r3() {
        let mut bindings = ControllerBindings::default();
        let compiled_default = CompiledControllerBindings::from_bindings(&bindings);
        assert!(compiled_default.unbound_r3);

        bindings.turbo_b = "RightThumb".to_string();
        let compiled_bound = CompiledControllerBindings::from_bindings(&bindings);
        assert!(!compiled_bound.unbound_r3);
    }
}
