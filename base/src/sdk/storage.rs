use std::{thread, time::Duration};

use once_cell::sync::Lazy;
use std::sync::RwLock;

use crate::{ddebug, dtrace, globals::storage, sdk::{get_datamodel, get_visualengine, player::{Character, ICharacter}}};
use super::classes::*;

#[derive(Clone, Debug)]
pub struct Storage {
    pub datamodel: DataModel,
    pub visualengine: VisualEngine,
    pub players: Players,
    pub character_list: Vec<Option<Character>>,
    pub local_player: Player,
    pub workspace: Workspace,
    pub camera: Camera,
}

pub fn get_storage() -> Storage {
    let datamodel: DataModel = DataModel { address: get_datamodel().unwrap() };
    let visualengine: VisualEngine = VisualEngine { address: get_visualengine().unwrap() };
    let players: Player = datamodel.get_players().unwrap();
    let local_player = players.get_local_player().unwrap();
    let mut character_list: Vec<Option<Character>> = Vec::new();
    let children = players.get_children();

    for p in children {
        if let Some(char_instance) = p.get_character() {
            if let Some(pc) = char_instance.to_character(Some(p)) {
                character_list.push(Some(pc));
            }
        }
    }

    let workspace: Workspace = datamodel.get_workspace().unwrap();
    let camera: Camera = workspace.get_current_camera().unwrap();

    Storage {
        datamodel,
        visualengine,
        players,
        character_list,
        local_player,
        workspace,
        camera
    }
}

pub fn init_storage() {
    ddebug!("init_storage() called!");
    thread::spawn(|| {
        loop {
            let new_store = get_storage();
            {
                let mut store = storage.write().unwrap();
                *store = new_store;
            }

            thread::sleep(Duration::from_secs(1));
        }
    });
}
