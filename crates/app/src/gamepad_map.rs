//! Din evenimentele gilrs în cele câteva apăsări de care are nevoie aplicația.
//! Crucea și stick-ul stâng sunt direcții și se repetă cât sunt ținute, ca o
//! tastă ținută apăsat (vezi `gamepad_repeat.rs`). Stick-ul contează ca apăsat de la 0,6 și ca eliberat
//! sub 0,3, ca să nu „tremure” când stă chiar în dreptul pragului.

use gilrs::{Axis, Button, EventType};

use crate::gamepad_repeat::Repeat;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pad {
    Up,
    Down,
    Left,
    Right,
    /// A pe Xbox, ✕ pe PlayStation.
    Accept,
    /// B pe Xbox, ○ pe PlayStation.
    Back,
    Start,
}

const PRESS: f32 = 0.6;
const RELEASE: f32 = 0.3;

/// Pe ce direcție stă acum fiecare axă a stick-ului.
#[derive(Default)]
pub struct Sticks {
    x: Option<Pad>,
    y: Option<Pad>,
}

/// Apăsarea nouă din `event`, dacă e una.
pub fn read(event: EventType, sticks: &mut Sticks, repeat: &mut Repeat) -> Option<Pad> {
    match event {
        EventType::ButtonPressed(button, _) => {
            let pad = pad_of(button)?;
            repeat.press(pad);
            Some(pad)
        }
        EventType::ButtonReleased(button, _) => {
            if let Some(pad) = pad_of(button) {
                repeat.release(pad);
            }
            None
        }
        // La gilrs, sus e pozitiv pe axa verticală.
        EventType::AxisChanged(Axis::LeftStickX, value, _) => {
            tilt(value, Pad::Right, Pad::Left, &mut sticks.x, repeat)
        }
        EventType::AxisChanged(Axis::LeftStickY, value, _) => {
            tilt(value, Pad::Up, Pad::Down, &mut sticks.y, repeat)
        }
        _ => None,
    }
}

fn pad_of(button: Button) -> Option<Pad> {
    match button {
        Button::South => Some(Pad::Accept),
        Button::East => Some(Pad::Back),
        Button::Start => Some(Pad::Start),
        Button::DPadUp => Some(Pad::Up),
        Button::DPadDown => Some(Pad::Down),
        Button::DPadLeft => Some(Pad::Left),
        Button::DPadRight => Some(Pad::Right),
        _ => None,
    }
}

/// Stick-ul pe o axă: o apăsare nouă doar când trece pragul spre o direcție.
fn tilt(
    value: f32,
    plus: Pad,
    minus: Pad,
    side: &mut Option<Pad>,
    repeat: &mut Repeat,
) -> Option<Pad> {
    let now = if value > PRESS {
        Some(plus)
    } else if value < -PRESS {
        Some(minus)
    } else if value.abs() < RELEASE {
        None
    } else {
        *side
    };
    if now == *side {
        return None;
    }
    if let Some(old) = *side {
        repeat.release(old);
    }
    *side = now;
    let pad = now?;
    repeat.press(pad);
    Some(pad)
}
