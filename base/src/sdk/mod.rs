use crate::{dtrace, globals::{mem_base_address, read}, offsets};

pub mod classes;
pub mod math;
pub mod storage;
pub mod player;

pub fn get_datamodel() -> Option<u64> {
    dtrace!("Finding fake datamodel ptr");
    let fake: u64 = read::<u64>(mem_base_address() + offsets::fake_data_model::POINTER).expect("Fake datamodel pointer not found (is roblox open?)");
    dtrace!("Finding datamodel inside {:#x}", fake);
    let dm = read::<u64>(fake + offsets::fake_data_model::REAL_DATA_MODEL);
    dtrace!("Datamodel at {:#x}", dm?);
    dm
}

pub fn get_visualengine() -> Option<u64> {
    dtrace!("Finding visualengine ptr");
    let addr = read::<u64>(mem_base_address() + offsets::visual_engine::POINTER);
    dtrace!("Visualengine at {:#x}", addr?);
    addr
}