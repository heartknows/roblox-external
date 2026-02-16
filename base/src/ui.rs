use crate::modules::config;
use imgui::*;
use lazy_static::lazy_static;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyNameTextA;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MAP_VIRTUAL_KEY_TYPE, MapVirtualKeyA,
};

lazy_static! {
    pub static ref SHOULD_EXIT: AtomicBool = AtomicBool::new(false);
    static ref WAITING_FOR_KEY: AtomicBool = AtomicBool::new(false);
    static ref IGNORE_KEYS: Mutex<[bool; 256]> = Mutex::new([false; 256]);
}

fn get_key_name(vk: i32) -> String {
    match vk {
        0 => "None".to_string(),
        1 => "Mouse Left".to_string(),
        2 => "Mouse Right".to_string(),
        4 => "Mouse Middle".to_string(),
        5 => "Mouse X1".to_string(),
        6 => "Mouse X2".to_string(),
        _ => {
            let scan_code = unsafe { MapVirtualKeyA(vk as u32, MAP_VIRTUAL_KEY_TYPE(0)) };
            let mut lparam = (scan_code << 16) as i32;

            match vk {
                0x21..=0x2E => {
                    lparam |= 1 << 24;
                }
                _ => {}
            }

            let mut buffer = [0u8; 128];
            unsafe {
                let len = GetKeyNameTextA(lparam, &mut buffer) as usize;
                if len > 0 {
                    return String::from_utf8_lossy(&buffer[..len]).to_string();
                }
            }
            format!("Key {}", vk)
        }
    }
}

fn hotkey(ui: &Ui, key: &mut i32) {
    let is_waiting = WAITING_FOR_KEY.load(Ordering::Relaxed);
    let label = if is_waiting {
        "...".to_string()
    } else {
        get_key_name(*key)
    };

    if ui.button(&label) {
        if let Ok(mut ignore_list) = IGNORE_KEYS.lock() {
            for vk in 1..256 {
                let state = unsafe { GetAsyncKeyState(vk) };
                ignore_list[vk as usize] = (state as u16 & 0x8000) != 0;
            }
        }
        WAITING_FOR_KEY.store(true, Ordering::Relaxed);
    }

    if is_waiting {
        if let Ok(mut ignore_list) = IGNORE_KEYS.lock() {
            for vk in 1..256 {
                let state = unsafe { GetAsyncKeyState(vk) };
                let currently_down = (state as u16 & 0x8000) != 0;

                if currently_down {
                    if !ignore_list[vk as usize] {
                        *key = vk;
                        WAITING_FOR_KEY.store(false, Ordering::Relaxed);
                        break;
                    }
                } else {
                    ignore_list[vk as usize] = false;
                }
            }
        }

        if ui.is_mouse_clicked(MouseButton::Left) && !ui.is_item_hovered() {
            WAITING_FOR_KEY.store(false, Ordering::Relaxed);
        }
    }
}

pub fn render_ui(ui: &mut Ui) {
    if let Ok(mut cfg) = config.lock() {
        if cfg.ui.visible {
            ui.window("cheetos")
                .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_RESIZE)
                .size([600.0, 450.0], Condition::FirstUseEver)
                .build(|| {
                    if let Some(_t) = ui.tab_bar("tabs") {
                        if let Some(_i) = ui.tab_item("combat") {
                            ui.child_window("combat").build(|| {
                                ui.child_window("aimlock")
                                    .child_flags(ChildFlags::BORDERS)
                                    .build(|| {
                                        ui.text("aimlock");
                                        ui.checkbox("enabled", &mut cfg.aimlock.enabled);
                                        hotkey(ui, &mut cfg.aimlock.key);
                                        ui.same_line();
                                        ui.text("key");
                                    });
                            });
                        }
                        if let Some(_i) = ui.tab_item("settings") {
                            ui.child_window("settings")
                                .child_flags(ChildFlags::BORDERS)
                                .build(|| {
                                    ui.text("settings");
                                    if ui.button("exit") {
                                        SHOULD_EXIT.store(true, Ordering::Relaxed);
                                    } 
                                });
                        }
                    }
                });
        }
    }
}
