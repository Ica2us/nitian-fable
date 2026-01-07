use crate::character::{Character, CharacterClass, CultivationRealm};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub name: String,
    pub description: String,
    pub region: Region,
    pub danger_level: u32,
    pub discovered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Region {
    MortalRealm,
    CultivationSect,
    DemonTerritory,
    AncientRuins,
    ImmortalPlane,
    HeavenlyRealm,
    VoidDimension,
}

impl Location {
    pub fn new(name: String, description: String, region: Region, danger_level: u32) -> Self {
        Location {
            name,
            description,
            region,
            danger_level,
            discovered: false,
        }
    }
}

pub struct World {
    pub locations: Vec<Location>,
    pub current_location: usize,
    pub conquered_territories: Vec<String>,
}

impl World {
    pub fn new() -> Self {
        let mut locations = vec![
            Location::new(
                String::from("Azure Cloud Village"),
                String::from("A peaceful village where your journey begins. Simple farmers and merchants live here, unaware of the greater world."),
                Region::MortalRealm,
                1,
            ),
            Location::new(
                String::from("Jade Mountain Sect"),
                String::from("A prestigious cultivation sect. Disciples train in the ancient arts of cultivation."),
                Region::CultivationSect,
                5,
            ),
            Location::new(
                String::from("Crimson Wastelands"),
                String::from("A desolate area corrupted by demonic energy. Only the strong survive here."),
                Region::DemonTerritory,
                15,
            ),
            Location::new(
                String::from("Forgotten Temple"),
                String::from("Ancient ruins containing secrets of a bygone era. Treasures and dangers await."),
                Region::AncientRuins,
                20,
            ),
            Location::new(
                String::from("Immortal's Peak"),
                String::from("The dwelling place of immortals. The air itself is filled with celestial energy."),
                Region::ImmortalPlane,
                30,
            ),
            Location::new(
                String::from("Nine Heavens Palace"),
                String::from("The seat of heavenly power. Only those who defy heaven can reach this place."),
                Region::HeavenlyRealm,
                50,
            ),
            Location::new(
                String::from("Eternal Void"),
                String::from("Beyond reality itself. The ultimate destination for those who seek to transcend all."),
                Region::VoidDimension,
                100,
            ),
        ];

        locations[0].discovered = true;

        World {
            locations,
            current_location: 0,
            conquered_territories: Vec::new(),
        }
    }

    pub fn get_current_location(&self) -> &Location {
        &self.locations[self.current_location]
    }

    pub fn get_current_location_mut(&mut self) -> &mut Location {
        &mut self.locations[self.current_location]
    }

    pub fn discover_location(&mut self, index: usize) {
        if index < self.locations.len() {
            self.locations[index].discovered = true;
        }
    }

    pub fn travel_to(&mut self, index: usize) -> Result<String, String> {
        if index >= self.locations.len() {
            return Err(String::from("Invalid location"));
        }

        if !self.locations[index].discovered {
            return Err(String::from("Location not yet discovered"));
        }

        self.current_location = index;
        Ok(format!("Traveled to {}", self.locations[index].name))
    }

    pub fn conquer_territory(&mut self, territory_name: String) {
        if !self.conquered_territories.contains(&territory_name) {
            self.conquered_territories.push(territory_name);
        }
    }

    pub fn get_available_locations(&self) -> Vec<(usize, &Location)> {
        self.locations
            .iter()
            .enumerate()
            .filter(|(_, loc)| loc.discovered)
            .collect()
    }

    pub fn generate_enemy(&self, player_level: u32) -> Character {
        let location = self.get_current_location();
        let enemy_level = player_level + location.danger_level - 1;

        let (name, class) = match location.region {
            Region::MortalRealm => (String::from("Bandit"), CharacterClass::Warrior),
            Region::CultivationSect => (String::from("Rival Disciple"), CharacterClass::Cultivator),
            Region::DemonTerritory => (String::from("Demon Warrior"), CharacterClass::DemonLord),
            Region::AncientRuins => (String::from("Ancient Guardian"), CharacterClass::Warrior),
            Region::ImmortalPlane => (String::from("Immortal Challenger"), CharacterClass::Cultivator),
            Region::HeavenlyRealm => (String::from("Heavenly General"), CharacterClass::Mage),
            Region::VoidDimension => (String::from("Void Entity"), CharacterClass::DemonLord),
        };

        let mut enemy = Character::new(name, class);

        for _ in 0..enemy_level.saturating_sub(1) {
            enemy.stats.level_up();
        }

        if location.danger_level >= 15 {
            enemy.advance_realm();
        }
        if location.danger_level >= 30 {
            enemy.advance_realm();
        }
        if location.danger_level >= 50 {
            enemy.advance_realm();
        }

        enemy
    }
}
