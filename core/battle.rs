use crate::data::{Move, Species, MoveType};

#[derive(Clone, Debug)]
pub struct BattleCreature {
    pub species: Species,
    pub current_hp: u32,
    pub moves: Vec<Move>,
}

impl BattleCreature {
    pub fn new(species: Species, moves: Vec<Move>) -> Self {
        let current_hp = species.base_hp;
        Self {
            species,
            current_hp,
            moves,
        }
    }

    pub fn attack(&mut self, target: &mut BattleCreature, move_: &Move) {
        let damage = (move_.power as f32 * self.attack_multiplier(target, move_)) as i32;
        if damage > 0 {
            target.current_hp = target.current_hp.saturating_sub(damage as u32);
        }
    }

    pub fn attack_multiplier(&self, target: &BattleCreature, move_: &Move) -> f32 {
        let mut multiplier = 1.0;
        for defender_type in &target.species.types {
            multiplier *= type_effectiveness(&move_.move_type, defender_type);
        }
        multiplier
    }

    pub fn is_fainted(&self) -> bool {
        self.current_hp == 0
    }
}

pub fn type_effectiveness(attack_type: &MoveType, defender_type: &MoveType) -> f32 {
    use MoveType::*;

    match (attack_type, defender_type) {
        // Super effective (2.0x)
        (Fire, Grass) | (Fire, Ice) | (Fire, Bug) | (Fire, Steel) => 2.0,
        (Water, Fire) | (Water, Ground) | (Water, Rock) => 2.0,
        (Grass, Water) | (Grass, Ground) | (Grass, Rock) => 2.0,
        (Electric, Water) | (Electric, Flying) => 2.0,
        (Ice, Grass) | (Ice, Ground) | (Ice, Flying) | (Ice, Dragon) => 2.0,
        (Fighting, Normal) | (Fighting, Ice) | (Fighting, Rock) | (Fighting, Dark) | (Fighting, Steel) => 2.0,
        (Poison, Grass) | (Poison, Fairy) => 2.0,
        (Ground, Fire) | (Ground, Electric) | (Ground, Poison) | (Ground, Rock) | (Ground, Steel) => 2.0,
        (Flying, Grass) | (Flying, Fighting) | (Flying, Bug) => 2.0,
        (Psychic, Fighting) | (Psychic, Poison) => 2.0,
        (Bug, Grass) | (Bug, Psychic) | (Bug, Dark) => 2.0,
        (Rock, Fire) | (Rock, Ice) | (Rock, Flying) | (Rock, Bug) => 2.0,
        (Ghost, Psychic) | (Ghost, Ghost) => 2.0,
        (Dragon, Dragon) => 2.0,
        (Dark, Psychic) | (Dark, Ghost) => 2.0,
        (Steel, Ice) | (Steel, Rock) | (Steel, Fairy) => 2.0,
        (Fairy, Fighting) | (Fairy, Dragon) | (Fairy, Dark) => 2.0,

        // Not very effective (0.5x)
        (Fire, Fire) | (Fire, Water) | (Fire, Rock) | (Fire, Dragon) => 0.5,
        (Water, Water) | (Water, Grass) | (Water, Dragon) => 0.5,
        (Grass, Fire) | (Grass, Grass) | (Grass, Poison) | (Grass, Flying) | (Grass, Bug) | (Grass, Dragon) | (Grass, Steel) => 0.5,
        (Electric, Electric) | (Electric, Grass) | (Electric, Dragon) => 0.5,
        (Ice, Fire) | (Ice, Water) | (Ice, Ice) | (Ice, Steel) => 0.5,
        (Fighting, Poison) | (Fighting, Flying) | (Fighting, Psychic) | (Fighting, Bug) | (Fighting, Fairy) => 0.5,
        (Poison, Poison) | (Poison, Ground) | (Poison, Rock) | (Poison, Ghost) => 0.5,
        (Ground, Grass) | (Ground, Bug) => 0.5,
        (Flying, Electric) | (Flying, Rock) | (Flying, Steel) => 0.5,
        (Psychic, Psychic) | (Psychic, Steel) => 0.5,
        (Bug, Fire) | (Bug, Fighting) | (Bug, Poison) | (Bug, Flying) | (Bug, Ghost) | (Bug, Steel) | (Bug, Fairy) => 0.5,
        (Rock, Fighting) | (Rock, Ground) | (Rock, Steel) => 0.5,
        (Ghost, Dark) => 0.5,
        (Dragon, Steel) => 0.5,
        (Dark, Fighting) | (Dark, Dark) | (Dark, Fairy) => 0.5,
        (Steel, Fire) | (Steel, Water) | (Steel, Electric) | (Steel, Steel) => 0.5,
        (Fairy, Fire) | (Fairy, Poison) | (Fairy, Steel) => 0.5,

        // No effect (0.0x)
        (Normal, Ghost) | (Fighting, Ghost) => 0.0,
        (Ghost, Normal) => 0.0,
        (Electric, Ground) => 0.0,
        (Poison, Steel) => 0.0,
        (Ground, Flying) => 0.0,
        (Psychic, Dark) => 0.0,
        (Dragon, Fairy) => 0.0,

        // Normal effectiveness (1.0x)
        _ => 1.0,
    }
}
