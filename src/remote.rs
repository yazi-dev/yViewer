use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use screenshots::Screen;
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, sync::mpsc::{self, Sender}};
use libjpeg_turbo_rs::{PixelFormat, Subsampling};

pub struct InputEvent {
    pub message: Value,
    pub display: usize,
    pub session: u64,
}

#[derive(Default)]
struct Held { keys: HashSet<Key>, buttons: HashSet<Button> }

pub fn input_sender() -> Sender<InputEvent> {
    let (sender, receiver) = mpsc::channel::<InputEvent>();
    std::thread::spawn(move || {
        let Ok(mut enigo) = Enigo::new(&Settings::default()) else { return };
        let mut sessions: HashMap<u64, Held> = HashMap::new();
        while let Ok(event) = receiver.recv() {
            if event.message["type"] == "releaseAll" {
                if let Some(held) = sessions.remove(&event.session) {
                    for key in held.keys { let _ = enigo.key(key, Direction::Release); }
                    for button in held.buttons { let _ = enigo.button(button, Direction::Release); }
                }
            } else {
                let held = sessions.entry(event.session).or_default();
                handle_input(&mut enigo, event, held);
            }
        }
    });
    sender
}

fn handle_input(enigo: &mut Enigo, event: InputEvent, held: &mut Held) {
    let value = &event.message;
    let kind = value["type"].as_str().unwrap_or("");
    match kind {
        "move" | "button" => {
            if let Ok(screens) = Screen::all() {
                if let Some(screen) = screens.get(event.display) {
                    let info = screen.display_info;
                    let x = info.x + (value["x"].as_f64().unwrap_or(0.5).clamp(0.0, 1.0) * f64::from(info.width)) as i32;
                    let y = info.y + (value["y"].as_f64().unwrap_or(0.5).clamp(0.0, 1.0) * f64::from(info.height)) as i32;
                    let _ = enigo.move_mouse(x, y, Coordinate::Abs);
                }
            }
            if kind == "button" {
                let button = match value["button"].as_i64().unwrap_or(0) { 1 => Button::Middle, 2 => Button::Right, _ => Button::Left };
                let direction = if value["down"].as_bool().unwrap_or(false) { Direction::Press } else { Direction::Release };
                let _ = enigo.button(button, direction);
                if direction == Direction::Press { held.buttons.insert(button); } else { held.buttons.remove(&button); }
            }
        }
        "wheel" => {
            let delta = value["delta"].as_i64().unwrap_or(0);
            let _ = enigo.scroll(-(delta / 120) as i32, Axis::Vertical);
        }
        "text" => { if let Some(text) = value["text"].as_str() { let _ = enigo.text(text); } }
        "key" => {
            if let Some(code) = value["code"].as_str().and_then(key_for_code) {
                let direction = if value["down"].as_bool().unwrap_or(false) { Direction::Press } else { Direction::Release };
                let _ = enigo.key(code.clone(), direction);
                if direction == Direction::Press { held.keys.insert(code); } else { held.keys.remove(&code); }
            }
        }
        _ => {}
    }
}

fn key_for_code(code: &str) -> Option<Key> {
    Some(match code {
        "Escape" => Key::Escape, "Tab" => Key::Tab, "Enter" => Key::Return,
        "Space" => Key::Space, "Backspace" => Key::Backspace, "Delete" => Key::Delete,
        "ArrowUp" => Key::UpArrow, "ArrowDown" => Key::DownArrow,
        "ArrowLeft" => Key::LeftArrow, "ArrowRight" => Key::RightArrow,
        "Home" => Key::Home, "End" => Key::End, "PageUp" => Key::PageUp, "PageDown" => Key::PageDown,
        "ShiftLeft" | "ShiftRight" => Key::Shift, "ControlLeft" | "ControlRight" => Key::Control,
        "AltLeft" | "AltRight" => Key::Alt, "MetaLeft" | "MetaRight" => Key::Meta,
        code if code.len() == 4 && code.starts_with("Key") && code.as_bytes()[3].is_ascii_uppercase() => Key::Other(code.as_bytes()[3] as u32),
        code if code.len() == 6 && code.starts_with("Digit") && code.as_bytes()[5].is_ascii_digit() => Key::Other(code.as_bytes()[5] as u32),
        _ => return None,
    })
}

pub fn capture_jpeg(screen: Screen, quality: i32) -> Result<Vec<u8>, String> {
    let frame = screen.capture().map_err(|err| err.to_string())?;
    libjpeg_turbo_rs::compress(frame.as_raw(), frame.width() as usize, frame.height() as usize,
        PixelFormat::Rgba, quality as u8, Subsampling::S420).map_err(|err| err.to_string())
}

pub fn displays() -> Vec<Value> {
    Screen::all().unwrap_or_default().iter().enumerate().map(|(index, screen)| {
        let info = screen.display_info;
        serde_json::json!({"id":index,"name":format!("Display {}", index+1),"width":info.width,"height":info.height,"primary":info.is_primary})
    }).collect()
}
