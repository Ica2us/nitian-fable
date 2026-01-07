use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SkillType {
    Physical,
    Magical,
    Hybrid,
    Cultivation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SkillEffect {
    Damage(i32),
    Heal(i32),
    Buff { stat: String, multiplier: f32, duration: u32 },
    Debuff { stat: String, multiplier: f32, duration: u32 },
    LifeSteal(i32, f32),
    AreaDamage(i32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub skill_type: SkillType,
    pub mana_cost: i32,
    pub cooldown: u32,
    pub current_cooldown: u32,
    pub effects: Vec<SkillEffect>,
    pub required_level: u32,
}

impl Skill {
    pub fn new(
        name: String,
        description: String,
        skill_type: SkillType,
        mana_cost: i32,
        cooldown: u32,
        effects: Vec<SkillEffect>,
        required_level: u32,
    ) -> Self {
        Skill {
            name,
            description,
            skill_type,
            mana_cost,
            cooldown,
            current_cooldown: 0,
            effects,
            required_level,
        }
    }

    pub fn is_available(&self) -> bool {
        self.current_cooldown == 0
    }

    pub fn tick_cooldown(&mut self) {
        if self.current_cooldown > 0 {
            self.current_cooldown -= 1;
        }
    }

    pub fn use_skill(&mut self) {
        self.current_cooldown = self.cooldown;
    }
}

pub fn get_starter_skills() -> Vec<Skill> {
    vec![
        Skill::new(
            String::from("Basic Strike"),
            String::from("A simple physical attack"),
            SkillType::Physical,
            5,
            1,
            vec![SkillEffect::Damage(15)],
            1,
        ),
        Skill::new(
            String::from("Qi Bolt"),
            String::from("Launch a bolt of qi energy"),
            SkillType::Magical,
            10,
            2,
            vec![SkillEffect::Damage(25)],
            1,
        ),
        Skill::new(
            String::from("Meditation"),
            String::from("Recover mana through meditation"),
            SkillType::Cultivation,
            0,
            3,
            vec![SkillEffect::Heal(20)],
            1,
        ),
    ]
}

pub fn get_advanced_skills() -> Vec<Skill> {
    vec![
        Skill::new(
            String::from("Heaven Splitting Strike"),
            String::from("A devastating attack that splits the heavens"),
            SkillType::Physical,
            30,
            5,
            vec![SkillEffect::Damage(100)],
            10,
        ),
        Skill::new(
            String::from("Soul Devouring Fist"),
            String::from("Absorb life force from your enemy"),
            SkillType::Hybrid,
            40,
            6,
            vec![SkillEffect::LifeSteal(80, 0.5)],
            15,
        ),
        Skill::new(
            String::from("Immortal's Wrath"),
            String::from("Unleash the fury of the immortals upon all enemies"),
            SkillType::Magical,
            100,
            10,
            vec![SkillEffect::AreaDamage(200)],
            20,
        ),
        Skill::new(
            String::from("Dragon's Ascension"),
            String::from("Transform into a dragon, increasing all stats"),
            SkillType::Cultivation,
            80,
            15,
            vec![
                SkillEffect::Buff {
                    stat: String::from("strength"),
                    multiplier: 2.0,
                    duration: 5,
                },
                SkillEffect::Buff {
                    stat: String::from("agility"),
                    multiplier: 2.0,
                    duration: 5,
                },
            ],
            25,
        ),
    ]
}
