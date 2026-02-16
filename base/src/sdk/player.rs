use crate::{dtrace, globals::read_storage};
use super::classes::*;

#[derive(Clone, Copy, Debug)]
pub struct Character {
    // Universal
    pub player: Option<Player>,
    pub model_instance: Option<ModelInstance>,
    pub humanoid_root_part: Option<Part>,
    pub head: Option<Part>,

    // R6
    pub torso: Option<Part>,
    pub right_arm: Option<Part>,
    pub left_arm: Option<Part>,
    pub right_leg: Option<Part>,
    pub left_leg: Option<Part>,

    // R15
    pub upper_torso: Option<Part>,
    pub lower_torso: Option<Part>,
    pub right_upper_arm: Option<Part>,
    pub right_lower_arm: Option<Part>,
    pub right_hand: Option<Part>,
    pub left_upper_arm: Option<Part>,
    pub left_lower_arm: Option<Part>,
    pub left_hand: Option<Part>,
    pub right_upper_leg: Option<Part>,
    pub right_lower_leg: Option<Part>,
    pub right_foot: Option<Part>,
    pub left_upper_leg: Option<Part>,
    pub left_lower_leg: Option<Part>,
    pub left_foot: Option<Part>,
}

pub trait ICharacter {
    fn to_character(&self, player: Option<Player>) -> Option<Character>;
}

impl ICharacter for ModelInstance {
    fn to_character(&self, player: Option<Player>) -> Option<Character> {
        let humanoid_root_part = self.find_first_child("HumanoidRootPart");
        let head = self.find_first_child("Head");

        let torso = self.find_first_child("Torso");
        let right_arm = self.find_first_child("Right Arm");
        let left_arm = self.find_first_child("Left Arm");
        let right_leg = self.find_first_child("Right Leg");
        let left_leg = self.find_first_child("Left Leg");

        // R15
        let upper_torso = self.find_first_child("UpperTorso");
        let lower_torso = self.find_first_child("LowerTorso");

        let right_upper_arm = self.find_first_child("RightUpperArm");
        let right_lower_arm = self.find_first_child("RightLowerArm");
        let right_hand = self.find_first_child("RightHand");

        let left_upper_arm = self.find_first_child("LeftUpperArm");
        let left_lower_arm = self.find_first_child("LeftLowerArm");
        let left_hand = self.find_first_child("LeftHand");

        let right_upper_leg = self.find_first_child("RightUpperLeg");
        let right_lower_leg = self.find_first_child("RightLowerLeg");
        let right_foot = self.find_first_child("RightFoot");

        let left_upper_leg = self.find_first_child("LeftUpperLeg");
        let left_lower_leg = self.find_first_child("LeftLowerLeg");
        let left_foot = self.find_first_child("LeftFoot");

        Some(Character {
            player,
            model_instance: Some(self.clone()),
            humanoid_root_part,
            head,
            torso,
            right_arm,
            left_arm,
            right_leg,
            left_leg,
            upper_torso,
            lower_torso,
            right_upper_arm,
            right_lower_arm,
            right_hand,
            left_upper_arm,
            left_lower_arm,
            left_hand,
            right_upper_leg,
            right_lower_leg,
            right_foot,
            left_upper_leg,
            left_lower_leg,
            left_foot,
        })
    }
}
