use gilrs::Button;
use minifb::Key;
use oxidenes::bus::Bus;
use oxidenes::cartridge::Cartridge;
use oxidenes::config::{ControllerBindings, InputBindings, KeyboardBindings};
use oxidenes::input_mapping::{
    analog_stick_to_dpad, controller_state_from_bindings, controller_state_from_gilrs_poll,
    format_controller_button_label, host_input_pair_from_os_snapshot,
    host_input_pair_from_snapshot, keyboard_state_from_bindings, AnalogStickState,
    ControllerInputSnapshot, DirectionalInput, GilrsControllerInputSnapshot, HostInputSnapshot,
    JoypadInputState, OsHostInputSnapshot,
};
use oxidenes::joypad::{Joypad, JoypadButton};
use std::collections::BTreeSet;

fn custom_keyboard_bindings() -> KeyboardBindings {
    KeyboardBindings {
        up: "I".to_string(),
        down: "K".to_string(),
        left: "J".to_string(),
        right: "L".to_string(),
        a: "F".to_string(),
        b: "G".to_string(),
        start: "H".to_string(),
        select: "U".to_string(),
        turbo_a: "T".to_string(),
        turbo_b: "Y".to_string(),
    }
}

fn make_minimal_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 16 + 16384 + 8192];
    rom[0] = 0x4E;
    rom[1] = 0x45;
    rom[2] = 0x53;
    rom[3] = 0x1A;
    rom[4] = 1;
    rom[5] = 1;
    rom
}

fn make_test_bus() -> Bus {
    let cart = Cartridge::new(&make_minimal_rom()).unwrap();
    Bus::new(cart)
}

fn serial_bits(mut joypad: Joypad) -> Vec<u8> {
    joypad.write(1);
    joypad.write(0);
    (0..8).map(|_| joypad.read()).collect()
}

fn serial_masks_from_bus(bus: &mut Bus) -> (u8, u8) {
    bus.cpu_write(0x4016, 1);
    bus.cpu_write(0x4016, 0);

    let mut p1 = 0;
    let mut p2 = 0;
    for bit in 0..8 {
        p1 |= (bus.cpu_read(0x4016) & 0x01) << bit;
        p2 |= (bus.cpu_read(0x4017) & 0x01) << bit;
    }

    (p1, p2)
}

#[test]
fn custom_keyboard_bindings_serialize_to_joypad_bits() {
    let bindings = custom_keyboard_bindings();
    let pressed = BTreeSet::from(["F", "H", "I", "L"]);

    let state = keyboard_state_from_bindings(&bindings, |key| pressed.contains(key), false);

    assert_eq!(state.to_mask(), 0x99);
    assert_eq!(
        state,
        JoypadInputState {
            a: true,
            start: true,
            up: true,
            right: true,
            ..JoypadInputState::default()
        }
    );

    let mut joypad = Joypad::new();
    state.apply_to_joypad(&mut joypad);
    assert!(joypad.get_button(JoypadButton::A));
    assert!(joypad.get_button(JoypadButton::Start));
    assert!(joypad.get_button(JoypadButton::Up));
    assert!(joypad.get_button(JoypadButton::Right));
    assert_eq!(serial_bits(joypad), vec![1, 0, 0, 1, 1, 0, 0, 1]);
}

#[test]
fn keyboard_turbo_bindings_only_press_buttons_when_gate_is_active() {
    let bindings = custom_keyboard_bindings();
    let pressed = BTreeSet::from(["T", "Y"]);

    let inactive = keyboard_state_from_bindings(&bindings, |key| pressed.contains(key), false);
    assert_eq!(inactive.to_mask(), 0x00);

    let active = keyboard_state_from_bindings(&bindings, |key| pressed.contains(key), true);
    assert_eq!(active.to_mask(), 0x03);
}

#[test]
fn controller_bindings_merge_remapped_buttons_dpad_and_stick() {
    let bindings = ControllerBindings {
        a: "East".to_string(),
        b: "North".to_string(),
        turbo_a: "RightTrigger".to_string(),
        turbo_b: "LeftTrigger".to_string(),
        start: "Mode".to_string(),
        select: "LeftThumb".to_string(),
        deadzone: 0.35,
    };
    let pressed = BTreeSet::from(["East", "LeftThumb"]);

    let state = controller_state_from_bindings(
        &bindings,
        |button| pressed.contains(button),
        DirectionalInput {
            down: true,
            ..DirectionalInput::default()
        },
        DirectionalInput {
            right: true,
            ..DirectionalInput::default()
        },
        false,
    );

    assert_eq!(state.to_mask(), 0xA5);
    assert_eq!(
        state,
        JoypadInputState {
            a: true,
            select: true,
            down: true,
            right: true,
            ..JoypadInputState::default()
        }
    );
}

#[test]
fn merged_keyboard_and_controller_states_match_joypad_mask_order() {
    let keyboard = JoypadInputState::from_mask(0x14);
    let controller = JoypadInputState::from_mask(0x83);
    let mut merged = keyboard;

    merged.merge(controller);

    assert_eq!(merged.to_mask(), 0x97);
}

#[test]
fn host_input_snapshot_serializes_injected_events_through_bus_ports() {
    let bindings = InputBindings::default();
    let snapshot = HostInputSnapshot {
        pressed_keys: &["K", "Enter", "Period", "RightCtrl"],
        controller_p1: Some(ControllerInputSnapshot {
            pressed_buttons: &["South"],
            dpad: DirectionalInput {
                right: true,
                ..DirectionalInput::default()
            },
            left_stick: DirectionalInput {
                up: true,
                ..DirectionalInput::default()
            },
        }),
        controller_p2: Some(ControllerInputSnapshot {
            pressed_buttons: &["Start"],
            dpad: DirectionalInput {
                down: true,
                ..DirectionalInput::default()
            },
            left_stick: DirectionalInput::default(),
        }),
    };

    let pair = host_input_pair_from_snapshot(&bindings, snapshot, false);

    assert_eq!(pair.p1.to_mask(), 0x9B);
    assert_eq!(pair.p2.to_mask(), 0x2D);

    let mut bus = make_test_bus();
    pair.apply_to_joypads(&mut bus.joypad1, &mut bus.joypad2);
    assert_eq!(serial_masks_from_bus(&mut bus), (0x9B, 0x2D));
}

#[test]
fn os_host_input_snapshot_uses_minifb_and_gilrs_events_for_bus_serialization() {
    let bindings = InputBindings::default();
    let snapshot = OsHostInputSnapshot {
        pressed_keys: &[Key::K, Key::Enter, Key::Period, Key::RightCtrl],
        controller_p1: Some(GilrsControllerInputSnapshot {
            pressed_buttons: &[Button::South],
            dpad: DirectionalInput {
                right: true,
                ..DirectionalInput::default()
            },
            left_stick: DirectionalInput {
                up: true,
                ..DirectionalInput::default()
            },
        }),
        controller_p2: Some(GilrsControllerInputSnapshot {
            pressed_buttons: &[Button::Start],
            dpad: DirectionalInput {
                down: true,
                ..DirectionalInput::default()
            },
            left_stick: DirectionalInput::default(),
        }),
    };

    let pair = host_input_pair_from_os_snapshot(&bindings, snapshot, false);

    assert_eq!(pair.p1.to_mask(), 0x9B);
    assert_eq!(pair.p2.to_mask(), 0x2D);

    let mut bus = make_test_bus();
    pair.apply_to_joypads(&mut bus.joypad1, &mut bus.joypad2);
    assert_eq!(serial_masks_from_bus(&mut bus), (0x9B, 0x2D));
}

#[test]
fn analog_stick_to_dpad_keeps_hysteresis_then_clears_below_release_threshold() {
    let mut stick = AnalogStickState::default();

    let initial = analog_stick_to_dpad(0.0, 0.31, 0.30, &mut stick);
    assert_eq!(
        initial,
        DirectionalInput {
            up: true,
            ..DirectionalInput::default()
        }
    );

    let held = analog_stick_to_dpad(0.0, 0.24, 0.30, &mut stick);
    assert_eq!(
        held,
        DirectionalInput {
            up: true,
            ..DirectionalInput::default()
        }
    );

    let released = analog_stick_to_dpad(0.0, 0.20, 0.30, &mut stick);
    assert_eq!(released, DirectionalInput::default());
    assert_eq!(stick, AnalogStickState::default());
}

#[test]
fn gilrs_poll_helper_serializes_buttons_axes_and_triggers_through_bus_ports() {
    let bindings = ControllerBindings::default();
    let pressed = [
        Button::West,
        Button::Start,
        Button::DPadLeft,
        Button::East,
        Button::RightTrigger2,
    ];
    let mut stick = AnalogStickState::default();

    let polled = controller_state_from_gilrs_poll(
        &bindings,
        |button| pressed.contains(&button),
        0.0,
        0.95,
        &mut stick,
        true,
    );

    assert!(polled.dpad.left);
    assert!(polled.left_stick.up);
    assert!(!polled.left_trigger);
    assert!(polled.right_trigger);
    assert_eq!(polled.state.to_mask(), 0x5B);

    let mut bus = make_test_bus();
    polled.state.apply_to_joypad(&mut bus.joypad1);
    assert_eq!(serial_masks_from_bus(&mut bus), (0x5B, 0x00));
}

#[test]
fn direct_ab_and_alt_by_presets_map_face_and_turbo_buttons() {
    let direct = ControllerBindings::direct_ab();
    let mut stick = AnalogStickState::default();

    let direct_a = controller_state_from_gilrs_poll(
        &direct,
        |b| b == Button::East,
        0.0,
        0.0,
        &mut stick,
        false,
    );
    assert!(direct_a.state.a && !direct_a.state.b);

    let direct_b = controller_state_from_gilrs_poll(
        &direct,
        |b| b == Button::South,
        0.0,
        0.0,
        &mut stick,
        false,
    );
    assert!(direct_b.state.b && !direct_b.state.a);

    let direct_turbo = controller_state_from_gilrs_poll(
        &direct,
        |b| b == Button::North || b == Button::West,
        0.0,
        0.0,
        &mut stick,
        true,
    );
    assert!(direct_turbo.state.a && direct_turbo.state.b);

    let alt = ControllerBindings::alt_by();
    let alt_a =
        controller_state_from_gilrs_poll(&alt, |b| b == Button::South, 0.0, 0.0, &mut stick, false);
    assert!(alt_a.state.a && !alt_a.state.b);

    let alt_b =
        controller_state_from_gilrs_poll(&alt, |b| b == Button::West, 0.0, 0.0, &mut stick, false);
    assert!(alt_b.state.b && !alt_b.state.a);

    let alt_turbo_a =
        controller_state_from_gilrs_poll(&alt, |b| b == Button::East, 0.0, 0.0, &mut stick, true);
    assert!(alt_turbo_a.state.a && !alt_turbo_a.state.b);

    let alt_turbo_b =
        controller_state_from_gilrs_poll(&alt, |b| b == Button::North, 0.0, 0.0, &mut stick, true);
    assert!(alt_turbo_b.state.b && !alt_turbo_b.state.a);
}

#[test]
fn controller_button_labels_format_readable_face_names() {
    assert_eq!(format_controller_button_label("East"), "EAST (B/A)");
    assert_eq!(format_controller_button_label("South"), "SOUTH (A/B)");
    assert_eq!(format_controller_button_label("North"), "NORTH (Y/X)");
    assert_eq!(format_controller_button_label("West"), "WEST (X/Y)");
    assert_eq!(format_controller_button_label("LeftTrigger"), "L1 / LB");
}

#[test]
fn custom_bound_triggers_are_excluded_from_lr_signals_while_unbound_sibling_triggers_work() {
    use oxidenes::input_mapping::{is_controller_button_bound, unbound_controller_lr_triggers};

    let custom = ControllerBindings {
        turbo_b: "LeftTrigger".to_string(),
        turbo_a: "RightTrigger".to_string(),
        ..Default::default()
    };

    assert!(is_controller_button_bound(&custom, Button::LeftTrigger));
    assert!(is_controller_button_bound(&custom, Button::RightTrigger));
    assert!(!is_controller_button_bound(&custom, Button::LeftTrigger2));
    assert!(!is_controller_button_bound(&custom, Button::RightTrigger2));

    let mut stick = AnalogStickState::default();
    // Pressing custom-bound L1/R1 activates turbo A/B on the joypad without raising left_trigger/right_trigger
    let bound_poll = controller_state_from_gilrs_poll(
        &custom,
        |b| b == Button::LeftTrigger || b == Button::RightTrigger,
        0.0,
        0.0,
        &mut stick,
        true,
    );
    assert!(bound_poll.state.a && bound_poll.state.b);
    assert!(!bound_poll.left_trigger);
    assert!(!bound_poll.right_trigger);
    assert_eq!(
        unbound_controller_lr_triggers(&custom, |b| {
            b == Button::LeftTrigger || b == Button::RightTrigger
        }),
        (false, false)
    );

    // Pressing unbound L2/R2 still raises left_trigger/right_trigger for state Load/Save
    let sibling_poll = controller_state_from_gilrs_poll(
        &custom,
        |b| b == Button::LeftTrigger2 || b == Button::RightTrigger2,
        0.0,
        0.0,
        &mut stick,
        true,
    );
    assert!(!sibling_poll.state.a && !sibling_poll.state.b);
    assert!(sibling_poll.left_trigger);
    assert!(sibling_poll.right_trigger);
    assert_eq!(
        unbound_controller_lr_triggers(&custom, |b| b == Button::LeftTrigger2),
        (true, false)
    );
    assert_eq!(
        unbound_controller_lr_triggers(&custom, |b| b == Button::RightTrigger2),
        (false, true)
    );
}

#[test]
fn decoupled_shoulders_separate_bumpers_from_analog_triggers() {
    use oxidenes::input_mapping::{unbound_controller_shoulders, CompiledInputBindings};

    let bindings = InputBindings::default();
    let compiled = CompiledInputBindings::from_bindings(&bindings);
    let mut stick = AnalogStickState::default();

    let l2_poll = controller_state_from_gilrs_poll(
        &bindings.controller_p1,
        |b| b == Button::LeftTrigger2,
        0.0,
        0.0,
        &mut stick,
        false,
    );
    assert!(!l2_poll.left_bumper && !l2_poll.right_bumper);
    assert!(l2_poll.left_trigger2 && !l2_poll.right_trigger2);
    assert!(l2_poll.left_trigger && !l2_poll.right_trigger);

    let r2_fast = compiled.poll_controller(
        false,
        |b| b == Button::RightTrigger2,
        0.0,
        0.0,
        &mut stick,
        false,
    );
    assert!(!r2_fast.left_bumper && !r2_fast.right_bumper);
    assert!(!r2_fast.left_trigger2 && r2_fast.right_trigger2);
    assert!(!r2_fast.left_trigger && r2_fast.right_trigger);

    let l1_r1 = unbound_controller_shoulders(&bindings.controller_p1, |b| {
        b == Button::LeftTrigger || b == Button::RightTrigger
    });
    assert_eq!(l1_r1, (true, true, false, false));

    let mut custom = bindings.controller_p1.clone();
    custom.turbo_a = "RightTrigger2".to_string();
    assert_eq!(
        unbound_controller_shoulders(&custom, |b| {
            b == Button::RightTrigger2 || b == Button::RightTrigger
        }),
        (false, true, false, false)
    );

    let (mut l2, mut r2) = (false, false);
    oxidenes::input_mapping::apply_analog_trigger_axes(0.45, 0.46, true, true, &mut l2, &mut r2);
    assert!(!l2 && r2);
    let (mut l2_bound, mut r2_bound) = (false, false);
    oxidenes::input_mapping::apply_analog_trigger_axes(
        1.0,
        1.0,
        false,
        false,
        &mut l2_bound,
        &mut r2_bound,
    );
    assert!(!l2_bound && !r2_bound);
}
