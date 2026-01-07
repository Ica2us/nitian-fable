use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub level: u32,
    pub experience: u64,
    pub health: i32,
    pub max_health: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub strength: i32,
    pub agility: i32,
    pub intelligence: i32,
    pub vitality: i32,
    pub luck: i32,
}

impl Stats {
    pub fn new() -> Self {
        Stats {
            level: 1,
            experience: 0,
            health: 100,
            max_health: 100,
            mana: 50,
            max_mana: 50,
            strength: 10,
            agility: 10,
            intelligence: 10,
            vitality: 10,
            luck: 5,
        }
    }

    pub fn level_up(&mut self) {
        self.level += 1;
        self.max_health += 20 + (self.vitality / 2);
        self.max_mana += 10 + (self.intelligence / 2);
        self.health = self.max_health;
        self.mana = self.max_mana;
        self.strength += 2;
        self.agility += 2;
        self.intelligence += 2;
        self.vitality += 2;
    }

    pub fn take_damage(&mut self, damage: i32) -> bool {
        self.health -= damage;
        self.health <= 0
    }

    pub fn heal(&mut self, amount: i32) {
        self.health = (self.health + amount).min(self.max_health);
    }

    pub fn restore_mana(&mut self, amount: i32) {
        self.mana = (self.mana + amount).min(self.max_mana);
    }

    pub fn use_mana(&mut self, cost: i32) -> bool {
        if self.mana >= cost {
            self.mana -= cost;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CharacterClass {
    Warrior,
    Mage,
    Assassin,
    Cultivator,
    DemonLord,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub class: CharacterClass,
    pub stats: Stats,
    pub title: String,
    pub cultivation_realm: CultivationRealm,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, PartialOrd)]
pub enum CultivationRealm {
    Mortal,
    BodyRefining,
    QiCondensation,
    FoundationEstablishment,
    GoldenCore,
    NascentSoul,
    SoulTransformation,
    Tribulation,
    Immortal,
    TrueImmortal,
    GodKing,
}

impl Character {
    pub fn new(name: String, class: CharacterClass) -> Self {
        let mut stats = Stats::new();

        match class {
            CharacterClass::Warrior => {
                stats.strength += 5;
                stats.vitality += 3;
            }
            CharacterClass::Mage => {
                stats.intelligence += 5;
                stats.max_mana += 30;
                stats.mana += 30;
            }
            CharacterClass::Assassin => {
                stats.agility += 5;
                stats.luck += 3;
            }
            CharacterClass::Cultivator => {
                stats.intelligence += 3;
                stats.vitality += 3;
                stats.strength += 2;
            }
            CharacterClass::DemonLord => {
                stats.strength += 4;
                stats.intelligence += 4;
                stats.max_health += 50;
                stats.health += 50;
            }
        }

        Character {
            name,
            class,
            stats,
            title: String::from("Novice"),
            cultivation_realm: CultivationRealm::Mortal,
        }
    }

    pub fn advance_realm(&mut self) -> bool {
        use CultivationRealm::*;

        let next_realm = match self.cultivation_realm {
            Mortal => BodyRefining,
            BodyRefining => QiCondensation,
            QiCondensation => FoundationEstablishment,
            FoundationEstablishment => GoldenCore,
            GoldenCore => NascentSoul,
            NascentSoul => SoulTransformation,
            SoulTransformation => Tribulation,
            Tribulation => Immortal,
            Immortal => TrueImmortal,
            TrueImmortal => GodKing,
            GodKing => return false,
        };

        self.cultivation_realm = next_realm;
        self.stats.max_health += 50;
        self.stats.max_mana += 50;
        self.stats.health = self.stats.max_health;
        self.stats.mana = self.stats.max_mana;
        self.stats.strength += 10;
        self.stats.agility += 10;
        self.stats.intelligence += 10;
        self.stats.vitality += 10;

        true
    }

    pub fn is_alive(&self) -> bool {
        self.stats.health > 0
    }
}
