use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::config;
use crate::sdk::classes::{ICamera, IPart, Part};
use crate::sdk::math::vectors::*;
use crate::{ddebug, dtrace, globals::read_storage};

fn get_mouse_pos() -> Vector2 {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    Vector2 {
        x: p.x as f32,
        y: p.y as f32,
    }
}

struct Selected {
    pub selected_part: Part,
}
impl Selected {
    pub fn new() -> Self {
        Self {
            selected_part: Part { address: 0x0 },
        }
    }

    pub fn reset(&mut self) {
        self.selected_part.address = 0x0;
    }

    pub fn is_valid(&self) -> bool {
        self.selected_part.address != 0x0 && self.selected_part.address != 0xFFFF_FFFF_FFFF_FFFF
    }
}

pub fn run() {
    let mut selected = Selected::new();

    loop {
        let mut aimlock_enabled = false;
        let mut aimlock_key: i32 = 0;
        let storage = read_storage();

        if let Ok(cfg) = config.lock() {
            aimlock_enabled = cfg.aimlock.enabled;
            aimlock_key = cfg.aimlock.key;
            let _aimlock_smoothness = cfg.aimlock.smoothness;
        }

        if !aimlock_enabled {
            selected.reset();
            thread::sleep(Duration::from_millis(200));
            continue;
        }

        let key_down = unsafe { (GetAsyncKeyState(aimlock_key) as u16 & 0x8000) != 0 };

        // Кнопка не зажата — сбрасываем цель и ждём
        if !key_down {
            if selected.is_valid() {
                selected.reset();
            }
            thread::sleep(Duration::from_millis(20));
            continue;
        }

        // Кнопка зажата — выбираем цель, если ещё не выбрана
        if !selected.is_valid() {
            let mut closest_dist = f32::MAX;
            let mut best = Selected::new();
            let mouse_pos = get_mouse_pos();

            for p in storage.character_list.iter() {
                if p.is_none() {
                    continue;
                }
                if p.unwrap().player.is_none() {
                    continue;
                }
                if p.unwrap().player.unwrap().address == storage.local_player.address {
                    continue;
                }
                if let Some(character) = p {
                    if let Some(head) = character.head {
                        if let Some(unwrapped_pos) = head.get_part_position() {
                            if let Some(screen_pos) = unwrapped_pos.to_screen() {
                                let dist: f32 = (screen_pos - mouse_pos).magnitude();

                                if dist < closest_dist {
                                    closest_dist = dist;
                                    best.selected_part = head;
                                }
                            }
                        }
                    }
                }
            }

            selected = best;
        }

        // Наводим на цель
        if selected.is_valid() {
            let camera_pos = match storage.camera.get_camera_position() {
                Some(p) => p,
                None => {
                    continue;
                }
            };

            let target_pos = match selected.selected_part.get_part_position() {
                Some(p) => p,
                None => {
                    selected.reset();
                    continue;
                }
            };

            let rot = camera_pos.look_at_matrix(target_pos);
            storage.camera.set_rotation(rot);
        }

        thread::yield_now();
    }
}