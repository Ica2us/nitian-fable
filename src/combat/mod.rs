use crate::character::Character;
use crate::skills::{Skill, SkillEffect};
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatState {
    pub turn: u32,
    pub active_buffs: Vec<ActiveEffect>,
    pub active_debuffs: Vec<ActiveEffect>,
    pub combo_counter: u32,
    pub last_action: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveEffect {
    pub effect_name: String,
    pub stat: String,
    pub multiplier: f32,
    pub remaining_turns: u32,
}

impl CombatState {
    pub fn new() -> Self {
        CombatState {
            turn: 0,
            active_buffs: Vec::new(),
            active_debuffs: Vec::new(),
            combo_counter: 0,
            last_action: None,
        }
    }

    pub fn next_turn(&mut self) {
        self.turn += 1;

        self.active_buffs.retain_mut(|buff| {
            buff.remaining_turns -= 1;
            buff.remaining_turns > 0
        });

        self.active_debuffs.retain_mut(|debuff| {
            debuff.remaining_turns -= 1;
            debuff.remaining_turns > 0
        });
    }

    pub fn add_buff(&mut self, stat: String, multiplier: f32, duration: u32) {
        self.active_buffs.push(ActiveEffect {
            effect_name: format!("{} Buff", stat),
            stat,
            multiplier,
            remaining_turns: duration,
        });
    }

    pub fn add_debuff(&mut self, stat: String, multiplier: f32, duration: u32) {
        self.active_debuffs.push(ActiveEffect {
            effect_name: format!("{} Debuff", stat),
            stat,
            multiplier,
            remaining_turns: duration,
        });
    }

    pub fn get_stat_multiplier(&self, stat: &str) -> f32 {
        let buff_mult: f32 = self
            .active_buffs
            .iter()
            .filter(|b| b.stat == stat)
            .map(|b| b.multiplier - 1.0)
            .sum();

        let debuff_mult: f32 = self
            .active_debuffs
            .iter()
            .filter(|d| d.stat == stat)
            .map(|d| 1.0 - d.multiplier)
            .sum();

        1.0 + buff_mult - debuff_mult
    }
}

#[derive(Debug)]
pub enum CombatAction {
    Attack,
    UseSkill(usize),
    Defend,
    Flee,
}

#[derive(Debug)]
pub struct CombatResult {
    pub damage_dealt: i32,
    pub damage_received: i32,
    pub message: String,
    pub target_defeated: bool,
    pub fled: bool,
}

pub struct CombatEngine {
    pub player_state: CombatState,
    pub enemy_state: CombatState,
}

impl CombatEngine {
    pub fn new() -> Self {
        CombatEngine {
            player_state: CombatState::new(),
            enemy_state: CombatState::new(),
        }
    }

    pub fn calculate_damage(
        &self,
        attacker: &Character,
        defender: &Character,
        base_damage: i32,
        state: &CombatState,
    ) -> i32 {
        let mut rng = rand::thread_rng();

        let str_mult = state.get_stat_multiplier("strength");
        let agi_mult = state.get_stat_multiplier("agility");

        let attack_power =
            (attacker.stats.strength as f32 * str_mult + attacker.stats.agility as f32 * agi_mult / 2.0) as i32;

        let defense = defender.stats.vitality + defender.stats.agility / 3;

        let raw_damage = base_damage + attack_power - defense / 2;

        let critical_chance = (attacker.stats.luck as f32 / 100.0).min(0.5);
        let is_critical = rng.gen::<f32>() < critical_chance;

        let damage = if is_critical {
            (raw_damage as f32 * 2.0) as i32
        } else {
            raw_damage
        };

        let variance = rng.gen_range(-5..=5);
        (damage + variance).max(1)
    }

    pub fn execute_player_action(
        &mut self,
        player: &mut Character,
        enemy: &mut Character,
        action: CombatAction,
        skills: &mut Vec<Skill>,
    ) -> CombatResult {
        let mut result = CombatResult {
            damage_dealt: 0,
            damage_received: 0,
            message: String::new(),
            target_defeated: false,
            fled: false,
        };

        match action {
            CombatAction::Attack => {
                let damage = self.calculate_damage(player, enemy, 10, &self.player_state);
                let is_dead = enemy.stats.take_damage(damage);

                self.player_state.combo_counter += 1;
                result.damage_dealt = damage;
                result.message = format!("You attack {} for {} damage!", enemy.name, damage);
                result.target_defeated = is_dead;
            }

            CombatAction::UseSkill(skill_index) => {
                if let Some(skill) = skills.get_mut(skill_index) {
                    if !skill.is_available() {
                        result.message = format!("{} is on cooldown!", skill.name);
                        return result;
                    }

                    if !player.stats.use_mana(skill.mana_cost) {
                        result.message = String::from("Not enough mana!");
                        return result;
                    }

                    skill.use_skill();
                    let mut total_damage = 0;

                    for effect in &skill.effects {
                        match effect {
                            SkillEffect::Damage(dmg) => {
                                let damage = self.calculate_damage(player, enemy, *dmg, &self.player_state);
                                let is_dead = enemy.stats.take_damage(damage);
                                total_damage += damage;
                                result.target_defeated = is_dead;
                            }
                            SkillEffect::Heal(amount) => {
                                player.stats.heal(*amount);
                                result.message.push_str(&format!(" Healed {} HP.", amount));
                            }
                            SkillEffect::Buff { stat, multiplier, duration } => {
                                self.player_state.add_buff(stat.clone(), *multiplier, *duration);
                                result.message.push_str(&format!(" {} increased!", stat));
                            }
                            SkillEffect::Debuff { stat, multiplier, duration } => {
                                self.enemy_state.add_debuff(stat.clone(), *multiplier, *duration);
                                result.message.push_str(&format!(" Enemy {} decreased!", stat));
                            }
                            SkillEffect::LifeSteal(dmg, steal_ratio) => {
                                let damage = self.calculate_damage(player, enemy, *dmg, &self.player_state);
                                let is_dead = enemy.stats.take_damage(damage);
                                total_damage += damage;
                                let heal_amount = (damage as f32 * steal_ratio) as i32;
                                player.stats.heal(heal_amount);
                                result.message.push_str(&format!(" Stole {} HP!", heal_amount));
                                result.target_defeated = is_dead;
                            }
                            SkillEffect::AreaDamage(dmg) => {
                                let damage = self.calculate_damage(player, enemy, *dmg, &self.player_state);
                                let is_dead = enemy.stats.take_damage(damage);
                                total_damage += damage;
                                result.target_defeated = is_dead;
                            }
                        }
                    }

                    result.damage_dealt = total_damage;
                    result.message = format!("Used {}! Dealt {} damage.{}", skill.name, total_damage, result.message);
                    self.player_state.combo_counter += 2;
                }
            }

            CombatAction::Defend => {
                self.player_state.add_buff(String::from("vitality"), 1.5, 1);
                player.stats.restore_mana(10);
                result.message = String::from("You take a defensive stance and recover 10 mana.");
                self.player_state.combo_counter = 0;
            }

            CombatAction::Flee => {
                let mut rng = rand::thread_rng();
                let flee_chance = 0.3 + (player.stats.agility as f32 / 200.0);

                if rng.gen::<f32>() < flee_chance {
                    result.fled = true;
                    result.message = String::from("You successfully fled from battle!");
                } else {
                    result.message = String::from("Failed to escape!");
                }
                self.player_state.combo_counter = 0;
            }
        }

        if !result.fled && !result.target_defeated {
            let enemy_damage = self.calculate_damage(enemy, player, 15, &self.enemy_state);
            let _ = player.stats.take_damage(enemy_damage);
            result.damage_received = enemy_damage;
            result.message.push_str(&format!(" {} attacks you for {} damage!", enemy.name, enemy_damage));
        }

        for skill in skills.iter_mut() {
            skill.tick_cooldown();
        }

        self.player_state.next_turn();
        self.enemy_state.next_turn();

        result
    }

    pub fn get_combo_bonus(&self) -> f32 {
        1.0 + (self.player_state.combo_counter as f32 * 0.1)
    }
}
