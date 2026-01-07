use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ItemType {
    Weapon,
    Armor,
    Consumable,
    QuestItem,
    Treasure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ItemRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Mythical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub description: String,
    pub item_type: ItemType,
    pub rarity: ItemRarity,
    pub value: u32,
    pub stat_bonuses: Vec<(String, i32)>,
}

impl Item {
    pub fn new(
        name: String,
        description: String,
        item_type: ItemType,
        rarity: ItemRarity,
        value: u32,
        stat_bonuses: Vec<(String, i32)>,
    ) -> Self {
        Item {
            name,
            description,
            item_type,
            rarity,
            value,
            stat_bonuses,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub items: Vec<Item>,
    pub gold: u32,
    pub max_capacity: usize,
}

impl Inventory {
    pub fn new() -> Self {
        Inventory {
            items: Vec::new(),
            gold: 100,
            max_capacity: 20,
        }
    }

    pub fn add_item(&mut self, item: Item) -> Result<String, String> {
        if self.items.len() >= self.max_capacity {
            return Err(String::from("Inventory is full!"));
        }

        let message = format!("Obtained: {}", item.name);
        self.items.push(item);
        Ok(message)
    }

    pub fn remove_item(&mut self, index: usize) -> Option<Item> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }

    pub fn add_gold(&mut self, amount: u32) {
        self.gold += amount;
    }

    pub fn remove_gold(&mut self, amount: u32) -> bool {
        if self.gold >= amount {
            self.gold -= amount;
            true
        } else {
            false
        }
    }

    pub fn get_items_by_type(&self, item_type: ItemType) -> Vec<&Item> {
        self.items
            .iter()
            .filter(|item| matches!(&item.item_type, t if std::mem::discriminant(t) == std::mem::discriminant(&item_type)))
            .collect()
    }
}

pub fn create_starter_items() -> Vec<Item> {
    vec![
        Item::new(
            String::from("Rusty Sword"),
            String::from("A worn blade, but better than bare hands."),
            ItemType::Weapon,
            ItemRarity::Common,
            10,
            vec![(String::from("strength"), 2)],
        ),
        Item::new(
            String::from("Cloth Armor"),
            String::from("Simple protective garments."),
            ItemType::Armor,
            ItemRarity::Common,
            15,
            vec![(String::from("vitality"), 3)],
        ),
        Item::new(
            String::from("Health Potion"),
            String::from("Restores 50 HP."),
            ItemType::Consumable,
            ItemRarity::Common,
            20,
            vec![],
        ),
    ]
}

pub fn create_legendary_items() -> Vec<Item> {
    vec![
        Item::new(
            String::from("Heaven's Bane"),
            String::from("A sword forged to slay gods. Its edge can cut through reality itself."),
            ItemType::Weapon,
            ItemRarity::Legendary,
            10000,
            vec![
                (String::from("strength"), 100),
                (String::from("agility"), 50),
            ],
        ),
        Item::new(
            String::from("Dragon Emperor's Armor"),
            String::from("Scales of the ancient Dragon Emperor, impervious to mortal weapons."),
            ItemType::Armor,
            ItemRarity::Mythical,
            15000,
            vec![
                (String::from("vitality"), 150),
                (String::from("strength"), 50),
            ],
        ),
        Item::new(
            String::from("Pill of Immortality"),
            String::from("A legendary pill that grants breakthrough to the next realm."),
            ItemType::Consumable,
            ItemRarity::Mythical,
            50000,
            vec![],
        ),
    ]
}
