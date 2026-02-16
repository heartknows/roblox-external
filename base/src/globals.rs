use once_cell::sync::Lazy;
use std::sync::RwLock;

use crate::memory::Memory;
use crate::sdk::storage::{Storage, get_storage};

fn mem_init() -> Memory {
    let mut memory = Memory::new();
    memory.set_pid("RobloxPlayerBeta.exe");

    if memory.pid == 0 {
        return memory;
    }

    memory.update_base_address();
    memory.update_handle();
    memory
}

#[allow(non_upper_case_globals)]
pub static mem: Lazy<RwLock<Memory>> = Lazy::new(|| {
    RwLock::new(mem_init())
});

pub fn read<T: Copy>(addr: u64) -> Option<T> {
    mem.read().unwrap().read::<T>(addr)
}

pub fn read_string(addr: u64) -> Option<String> {
    mem.read().unwrap().read_string(addr)
}

pub fn write<T: Copy>(addr: u64, value: T) {
    mem.read().unwrap().write(addr, value)
}

pub fn mem_base_address() -> u64 {
    mem.read().unwrap().base_address
}

#[allow(non_upper_case_globals)]
pub static storage: Lazy<RwLock<Storage>> = Lazy::new(|| {
    RwLock::new(get_storage())
});

pub fn read_storage() -> Storage {
    storage.read().unwrap().clone()
}
