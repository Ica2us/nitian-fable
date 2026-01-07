mod character;
mod combat;
mod items;
mod skills;
mod story;
mod world;

use character::{Character, CharacterClass};
use combat::{CombatAction, CombatEngine};
use items::Inventory;
use skills::{get_advanced_skills, get_starter_skills, Skill};
use story::StoryManager;
use world::World;

use std::io::{self, Write};

struct GameState {
    player: Character,
    world: World,
    story: StoryManager,
    inventory: Inventory,
    skills: Vec<Skill>,
    battles_won: u32,
}

impl GameState {
    fn new(player_name: String, class: CharacterClass) -> Self {
        let player = Character::new(player_name, class);
        let mut inventory = Inventory::new();

        for item in items::create_starter_items() {
            let _ = inventory.add_item(item);
        }

        let skills = get_starter_skills();

        GameState {
            player,
            world: World::new(),
            story: StoryManager::new(),
            inventory,
            skills,
            battles_won: 0,
        }
    }

    fn check_progression(&mut self) {
        if self.battles_won == 1 {
            self.story.complete_event(2);
            println!("\n🎉 Story Progress: First Steps completed!");
        }

        if self.player.cultivation_realm >= character::CultivationRealm::QiCondensation {
            self.story.complete_event(3);
        }

        if self.world.conquered_territories.len() >= 3 {
            self.story.complete_event(4);
        }

        if self.player.cultivation_realm >= character::CultivationRealm::Immortal {
            self.story.complete_event(6);
            self.story.progress_arc();
        }
    }

    fn unlock_new_skills(&mut self) {
        if self.player.stats.level >= 10 && self.skills.len() < 5 {
            println!("\n🌟 New skills unlocked!");
            for skill in get_advanced_skills() {
                if skill.required_level <= self.player.stats.level {
                    self.skills.push(skill);
                }
            }
        }
    }
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn display_character_info(game: &GameState) {
    println!("\n╔════════════════ CHARACTER ════════════════╗");
    println!("║ Name: {:<36} ║", game.player.name);
    println!("║ Class: {:<35} ║", format!("{:?}", game.player.class));
    println!("║ Title: {:<35} ║", game.player.title);
    println!("║ Realm: {:<35} ║", format!("{:?}", game.player.cultivation_realm));
    println!("╠═══════════════════════════════════════════╣");
    println!("║ Level: {:<6} Experience: {:<16} ║", game.player.stats.level, game.player.stats.experience);
    println!("║ HP: {}/{:<30} ║", game.player.stats.health, game.player.stats.max_health);
    println!("║ MP: {}/{:<30} ║", game.player.stats.mana, game.player.stats.max_mana);
    println!("╠═══════════════════════════════════════════╣");
    println!("║ STR: {:<4} AGI: {:<4} INT: {:<4} VIT: {:<4} ║",
        game.player.stats.strength,
        game.player.stats.agility,
        game.player.stats.intelligence,
        game.player.stats.vitality
    );
    println!("║ LUCK: {:<35} ║", game.player.stats.luck);
    println!("╠═══════════════════════════════════════════╣");
    println!("║ Gold: {:<34} ║", game.inventory.gold);
    println!("║ Battles Won: {:<26} ║", game.battles_won);
    println!("╚═══════════════════════════════════════════╝");
}

fn display_world_info(game: &GameState) {
    println!("\n╔════════════════ WORLD ════════════════╗");
    let current = game.world.get_current_location();
    println!("║ Current Location: {:<23} ║", current.name);
    println!("║ Region: {:<31} ║", format!("{:?}", current.region));
    println!("║ Danger Level: {:<25} ║", current.danger_level);
    println!("╠═══════════════════════════════════════╣");
    println!("║ Description:                          ║");
    for line in textwrap_simple(&current.description, 37) {
        println!("║ {:<37} ║", line);
    }
    println!("╚═══════════════════════════════════════╝");
}

fn textwrap_simple(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut current_line = String::new();

    for word in words {
        if current_line.len() + word.len() + 1 <= width {
            if !current_line.is_empty() {
                current_line.push(' ');
            }
            current_line.push_str(word);
        } else {
            if !current_line.is_empty() {
                lines.push(current_line.clone());
            }
            current_line = word.to_string();
        }
    }

    if !current_line.is_empty() {
        lines.push(current_line);
    }

    lines
}

fn main_menu(game: &mut GameState) {
    loop {
        println!("\n╔════════════════ MAIN MENU ════════════════╗");
        println!("║ 1. View Character                         ║");
        println!("║ 2. Explore / Hunt                         ║");
        println!("║ 3. Travel                                 ║");
        println!("║ 4. Cultivate (Level Up)                   ║");
        println!("║ 5. View Skills                            ║");
        println!("║ 6. View Inventory                         ║");
        println!("║ 7. Story Progress                         ║");
        println!("║ 8. Advance Cultivation Realm              ║");
        println!("║ 9. Save & Quit                            ║");
        println!("╚═══════════════════════════════════════════╝");

        let choice = get_input("Choose an option: ");

        match choice.as_str() {
            "1" => display_character_info(game),
            "2" => explore_and_combat(game),
            "3" => travel_menu(game),
            "4" => cultivate(game),
            "5" => view_skills(game),
            "6" => view_inventory(game),
            "7" => view_story(game),
            "8" => advance_realm(game),
            "9" => {
                println!("\nThank you for playing 逆天神话 - Nitian Fable!");
                println!("Your legend continues...");
                break;
            }
            _ => println!("Invalid choice!"),
        }
    }
}

fn explore_and_combat(game: &mut GameState) {
    display_world_info(game);

    println!("\n🗡️  You venture forth seeking challenges...");

    let enemy = game.world.generate_enemy(game.player.stats.level);
    println!("\n⚔️  A wild {} appears! (Level {})", enemy.name, enemy.stats.level);
    println!("HP: {}/{}", enemy.stats.health, enemy.stats.max_health);

    let choice = get_input("\nEngage in combat? (y/n): ");

    if choice.to_lowercase() == "y" {
        combat_loop(game, enemy);
    }
}

fn combat_loop(game: &mut GameState, mut enemy: Character) {
    let mut combat_engine = CombatEngine::new();

    println!("\n╔════════════════ COMBAT START ════════════════╗");

    while game.player.is_alive() && enemy.is_alive() {
        println!("\n┌─────────────────────────────────────────────┐");
        println!("│ Your HP: {}/{} | MP: {}/{}",
            game.player.stats.health, game.player.stats.max_health,
            game.player.stats.mana, game.player.stats.max_mana);
        println!("│ Enemy HP: {}/{}", enemy.stats.health, enemy.stats.max_health);
        println!("│ Combo: {}x", combat_engine.player_state.combo_counter);
        println!("└─────────────────────────────────────────────┘");

        println!("\nActions:");
        println!("1. Basic Attack");
        println!("2. Use Skill");
        println!("3. Defend");
        println!("4. Flee");

        let action_choice = get_input("Choose action: ");

        let action = match action_choice.as_str() {
            "1" => CombatAction::Attack,
            "2" => {
                println!("\nAvailable Skills:");
                for (i, skill) in game.skills.iter().enumerate() {
                    let cooldown_info = if skill.is_available() {
                        "Ready"
                    } else {
                        "On Cooldown"
                    };
                    println!("{}. {} (Cost: {} MP) - {} [{}]",
                        i + 1, skill.name, skill.mana_cost, skill.description, cooldown_info);
                }

                let skill_choice = get_input("Choose skill (or 0 to cancel): ");
                if let Ok(idx) = skill_choice.parse::<usize>() {
                    if idx > 0 && idx <= game.skills.len() {
                        CombatAction::UseSkill(idx - 1)
                    } else {
                        continue;
                    }
                } else {
                    continue;
                }
            }
            "3" => CombatAction::Defend,
            "4" => CombatAction::Flee,
            _ => {
                println!("Invalid action!");
                continue;
            }
        };

        let result = combat_engine.execute_player_action(
            &mut game.player,
            &mut enemy,
            action,
            &mut game.skills,
        );

        println!("\n{}", result.message);

        if result.fled {
            println!("\n╚════════════════ COMBAT END ════════════════╝");
            return;
        }

        if result.target_defeated {
            println!("\n🎉 Victory! You defeated {}!", enemy.name);

            let exp_gained = enemy.stats.level * 50;
            let gold_gained = enemy.stats.level * 10;

            game.player.stats.experience += exp_gained as u64;
            game.inventory.add_gold(gold_gained);
            game.battles_won += 1;

            println!("Gained {} EXP and {} gold!", exp_gained, gold_gained);

            if game.player.stats.experience >= game.player.stats.level as u64 * 100 {
                game.player.stats.level_up();
                println!("\n⬆️  LEVEL UP! You are now level {}!", game.player.stats.level);
                game.unlock_new_skills();
            }

            game.check_progression();

            println!("\n╚════════════════ COMBAT END ════════════════╝");
            get_input("\nPress Enter to continue...");
            return;
        }

        if !game.player.is_alive() {
            println!("\n💀 You have been defeated...");
            println!("But your legend does not end here!");

            game.player.stats.health = game.player.stats.max_health / 2;
            game.player.stats.mana = game.player.stats.max_mana / 2;

            println!("\n╚════════════════ COMBAT END ════════════════╝");
            get_input("\nPress Enter to continue...");
            return;
        }
    }
}

fn travel_menu(game: &mut GameState) {
    println!("\n╔════════════════ TRAVEL ════════════════╗");
    println!("║ Available Locations:                   ║");

    let locations = game.world.get_available_locations();

    for (i, (idx, loc)) in locations.iter().enumerate() {
        let conquered = if game.world.conquered_territories.contains(&loc.name) {
            " [CONQUERED]"
        } else {
            ""
        };
        println!("║ {}. {:<30}{} ║", i + 1, loc.name, conquered);
        println!("║    Danger: {:<28} ║", loc.danger_level);
    }

    println!("╚════════════════════════════════════════╝");

    let choice = get_input("\nChoose location (0 to cancel): ");

    if let Ok(idx) = choice.parse::<usize>() {
        if idx > 0 && idx <= locations.len() {
            let location_idx = locations[idx - 1].0;
            match game.world.travel_to(location_idx) {
                Ok(msg) => {
                    println!("{}", msg);
                    display_world_info(game);
                }
                Err(e) => println!("Error: {}", e),
            }
        }
    }
}

fn cultivate(game: &mut GameState) {
    println!("\n🧘 You enter deep meditation...");

    let exp_cost = game.player.stats.level as u64 * 100;

    if game.player.stats.experience >= exp_cost {
        game.player.stats.experience -= exp_cost;
        game.player.stats.level_up();
        println!("\n✨ Cultivation successful! Level up to {}!", game.player.stats.level);
        game.unlock_new_skills();
    } else {
        println!("\n❌ Not enough experience. Need {} more EXP.", exp_cost - game.player.stats.experience);
    }
}

fn view_skills(game: &GameState) {
    println!("\n╔════════════════ SKILLS ════════════════╗");

    for (i, skill) in game.skills.iter().enumerate() {
        println!("║ {}. {:<35} ║", i + 1, skill.name);
        println!("║    Cost: {} MP | Cooldown: {} turns   ║", skill.mana_cost, skill.cooldown);
        println!("║    {:<35} ║", skill.description);
        println!("╠════════════════════════════════════════╣");
    }

    println!("╚════════════════════════════════════════╝");
}

fn view_inventory(game: &GameState) {
    println!("\n╔════════════════ INVENTORY ════════════════╗");
    println!("║ Gold: {:<35} ║", game.inventory.gold);
    println!("║ Items: {}/{:<30} ║", game.inventory.items.len(), game.inventory.max_capacity);
    println!("╠═══════════════════════════════════════════╣");

    for (i, item) in game.inventory.items.iter().enumerate() {
        println!("║ {}. {:<37} ║", i + 1, item.name);
        println!("║    {:?} - {:?:<22} ║", item.item_type, item.rarity);
    }

    println!("╚═══════════════════════════════════════════╝");
}

fn view_story(game: &GameState) {
    println!("\n╔════════════════ STORY PROGRESS ════════════════╗");
    println!("║ Current Arc: {:<33} ║", format!("{:?}", game.story.current_arc));
    println!("╠════════════════════════════════════════════════╣");

    println!("║ Completed Events:                              ║");
    for event in game.story.get_completed_events() {
        println!("║ ✓ {:<44} ║", event.title);
    }

    println!("╠════════════════════════════════════════════════╣");
    println!("║ Ongoing Events:                                ║");
    for event in game.story.get_current_events() {
        println!("║ ○ {:<44} ║", event.title);
    }

    println!("╚════════════════════════════════════════════════╝");
}

fn advance_realm(game: &mut GameState) {
    println!("\n🌌 You attempt to break through to the next cultivation realm...");
    println!("Current Realm: {:?}", game.player.cultivation_realm);

    if game.player.advance_realm() {
        println!("\n🎊 Breakthrough successful!");
        println!("New Realm: {:?}", game.player.cultivation_realm);
        println!("Your power has increased dramatically!");

        if game.player.cultivation_realm == character::CultivationRealm::QiCondensation {
            game.world.discover_location(1);
            println!("\n🗺️  New location discovered: Jade Mountain Sect!");
        } else if game.player.cultivation_realm == character::CultivationRealm::GoldenCore {
            game.world.discover_location(2);
            game.world.discover_location(3);
            println!("\n🗺️  New locations discovered!");
        } else if game.player.cultivation_realm == character::CultivationRealm::Immortal {
            game.world.discover_location(4);
            game.world.discover_location(5);
            println!("\n🗺️  Immortal Realms now accessible!");
        } else if game.player.cultivation_realm == character::CultivationRealm::GodKing {
            game.world.discover_location(6);
            println!("\n🗺️  The Eternal Void awaits...");
        }
    } else {
        println!("\n❌ You have reached the pinnacle of cultivation!");
    }
}

fn main() {
    clear_screen();

    let story = StoryManager::new();
    println!("{}", story.display_intro());

    get_input("\nPress Enter to begin your journey...");

    let name = get_input("\nEnter your name, young cultivator: ");

    println!("\nChoose your path:");
    println!("1. Warrior - Master of physical combat");
    println!("2. Mage - Wielder of arcane power");
    println!("3. Assassin - Swift and deadly");
    println!("4. Cultivator - Balanced path of enlightenment");
    println!("5. Demon Lord - Embrace dark power");

    let class_choice = get_input("Choose your class (1-5): ");

    let class = match class_choice.as_str() {
        "1" => CharacterClass::Warrior,
        "2" => CharacterClass::Mage,
        "3" => CharacterClass::Assassin,
        "4" => CharacterClass::Cultivator,
        "5" => CharacterClass::DemonLord,
        _ => {
            println!("Invalid choice. Defaulting to Cultivator.");
            CharacterClass::Cultivator
        }
    };

    let mut game = GameState::new(name, class);

    println!("\n🌟 Welcome, {}! Your legend as {:?} begins!", game.player.name, game.player.class);

    get_input("\nPress Enter to continue...");

    main_menu(&mut game);
}
