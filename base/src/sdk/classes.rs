use crate::{globals::{read, read_string, write}, offsets, dtrace};
use super::{math::{vectors::*, matrixes::*}};

#[derive(Clone, Copy, Debug)]
pub struct Instance {
    pub address: u64,
}
impl Instance {
    pub fn get_name(&self) -> String {
        let name_addr = read::<u64>(self.address + offsets::instance::NAME).unwrap();
        read_string(name_addr).unwrap()
    }

    pub fn get_class(&self) -> String {
        let class_addr = read::<u64>(self.address + offsets::instance::CLASS_DESCRIPTOR).unwrap();
        let class_name_addr = read::<u64>(class_addr + offsets::instance::CLASS_NAME).unwrap();
        read_string(class_name_addr).unwrap()
    }

    pub fn get_children(&self) -> Vec<Instance> {
        let mut children = Vec::new();

        let start = match read::<u64>(self.address + offsets::instance::CHILDREN_START) {
            Some(v) => v,
            None => return children,
        };

        let end = match read::<u64>(start + offsets::instance::CHILDREN_END) {
            Some(v) => v,
            None => return children,
        };

        let mut current = match read::<u64>(start) {
            Some(v) => v,
            None => return children,
        };

        while current != end {
            if let Some(addr) = read::<u64>(current) {
                if addr != 0 {
                    children.push(Instance { address: addr });
                }
            }
            current += 0x10;
        }

        children
    }
    
    pub fn find_first_child(&self, name: &str) -> Option<Instance> {
        self.get_children()
            .into_iter()
            .find(|child| child.get_name() == name)
    }

    pub fn find_first_child_of_class(&self, class_name: &str) -> Option<Instance> {
        self.get_children()
            .into_iter()
            .find(|child| child.get_class() == class_name)
    }
}

pub type Part = Instance;
pub trait IPart {
    fn get_part_position(&self) -> Option<Vector3>;
}
impl IPart for Instance {
    fn get_part_position(&self) -> Option<Vector3> {
        let primitive = read::<u64>(self.address + offsets::base_part::PRIMITIVE)?;
        read::<Vector3>(primitive + offsets::base_part::POSITION)
    }
}

pub type Camera = Instance;
pub trait ICamera {
    fn get_rotation(&self) -> Option<Matrix3>;
    fn get_camera_position(&self) -> Option<Vector3>;

    fn set_rotation(&self, value: Matrix3);
}
impl ICamera for Instance {
    fn get_rotation(&self) -> Option<Matrix3> {
        read::<Matrix3>(self.address + offsets::camera::ROTATION)
    }

    fn get_camera_position(&self) -> Option<Vector3> {
        read::<Vector3>(self.address + offsets::camera::POSITION)
    }

    fn set_rotation(&self, value: Matrix3) {
        write(self.address + offsets::camera::ROTATION, value)
    }
}

pub type ModelInstance = Instance;

pub type Player = Instance;
pub trait IPlayer {
    fn get_character(&self) -> Option<ModelInstance>;
}
impl IPlayer for Instance {
    fn get_character(&self) -> Option<ModelInstance> {
        Some(ModelInstance { address: read::<u64>(self.address + offsets::player::MODEL_INSTANCE)? })
    }
}

pub type Players = Instance;
pub trait IPlayers {
    fn get_player_list(&self) -> Vec<Player>;
    fn get_local_player(&self) -> Option<Player>;
}
impl IPlayers for Instance {
    fn get_player_list(&self) -> Vec<Player> {
        self.get_children()
    }

    fn get_local_player(&self) -> Option<Player> {
        Some(Player {
            address: read::<u64>(self.address + offsets::player::LOCAL_PLAYER).unwrap()
        })
    }
}

pub type Lighting = Instance;

pub type Workspace = Instance;
pub trait IWorkspace {
    fn get_lighting(&self) -> Option<Lighting>;
    fn get_current_camera(&self) -> Option<Camera>;
}
impl IWorkspace for Instance {
    fn get_lighting(&self) -> Option<Lighting> {
        self.find_first_child_of_class("Lighting")
    }

    fn get_current_camera(&self) -> Option<Camera> {
        Some(Camera { address: read::<u64>(self.address + offsets::workspace::CURRENT_CAMERA)? })
    }
}

pub type DataModel = Instance;
pub trait IDataModel {
    fn get_players(&self) -> Option<Instance>;
    fn get_workspace(&self) -> Option<Workspace>;
}

impl IDataModel for Instance {
    fn get_players(&self) -> Option<Players> {
        self.find_first_child_of_class("Players")
    }

    fn get_workspace(&self) -> Option<Workspace> {
        self.find_first_child_of_class("Workspace")
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VisualEngine {
    pub address: u64
}
impl VisualEngine {
    pub fn get_view_matrix(&self) -> Option<Matrix4> {
        read::<Matrix4>(self.address + offsets::visual_engine::VIEW_MATRIX)
    }

    pub fn get_dimensions(&self) -> Option<Vector2> {
        read::<Vector2>(self.address + offsets::visual_engine::DIMENSIONS)
    }
}