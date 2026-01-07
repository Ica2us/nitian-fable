# 逆天神话 - Nitian Fable

**Heaven-Defying Legend**

A text-based RPG written in Rust about an extraordinary individual's journey to conquer the world.

## Overview

Nitian Fable is a cultivation-themed RPG where you start as a mortal and progress through various cultivation realms, battling enemies, collecting treasures, and ultimately defying heaven itself to become the supreme ruler of all existence.

## Features

### Complex Combat System
- **Turn-based combat** with strategic depth
- **Combo system** that rewards aggressive play
- **Skill system** with cooldowns and mana management
- **Buff/Debuff mechanics** for tactical combat
- **Critical hits** based on luck stat
- **Life steal, area damage**, and various skill effects

### Character Progression
- **Multiple character classes**: Warrior, Mage, Assassin, Cultivator, Demon Lord
- **Cultivation realms**: Progress from Mortal to God King
- **Experience and leveling system**
- **Dynamic stat growth** based on class and realm
- **Skill unlocking** at higher levels

### World Exploration
- **7 unique regions** to discover and conquer
- **Dynamic difficulty scaling** based on location
- **Territory conquest system**
- **Enemies that scale with your level** and location

### Story System
- **8 major story events** tracking your journey
- **Multiple story arcs** from humble beginnings to world domination
- **Achievement tracking**
- **Dynamic progression** based on your actions

### Inventory & Items
- **Item rarity system**: Common to Mythical
- **Weapons and armor** with stat bonuses
- **Consumables** for healing and breakthroughs
- **Gold economy**

## Project Structure

```
nitian-fable/
├── Cargo.toml
└── src/
    ├── main.rs              # Main game loop and UI
    ├── character/
    │   └── mod.rs          # Character stats, classes, cultivation realms
    ├── combat/
    │   └── mod.rs          # Combat engine, actions, buffs/debuffs
    ├── skills/
    │   └── mod.rs          # Skill system and predefined skills
    ├── items/
    │   └── mod.rs          # Item system and inventory management
    ├── world/
    │   └── mod.rs          # World locations, regions, enemy generation
    └── story/
        └── mod.rs          # Story events, arcs, achievements
```

## Building and Running

### Prerequisites
- Rust toolchain (rustc 1.70+)
- Cargo package manager

### Build
```bash
cd nitian-fable
cargo build --release
```

### Run
```bash
cargo run --release
```

## Gameplay Guide

### Starting the Game
1. Enter your character name
2. Choose your class (each has different stat bonuses)
3. Begin your journey in Azure Cloud Village

### Main Menu Options
- **View Character**: Check your stats, level, and cultivation realm
- **Explore/Hunt**: Find and battle enemies in your current location
- **Travel**: Move between discovered locations
- **Cultivate**: Spend experience to level up
- **View Skills**: See available skills and their effects
- **View Inventory**: Check items and gold
- **Story Progress**: Track completed and ongoing story events
- **Advance Realm**: Break through to the next cultivation realm

### Combat
During battle you can:
- **Basic Attack**: Simple physical attack
- **Use Skill**: Cast powerful abilities (costs mana)
- **Defend**: Reduce incoming damage and recover mana
- **Flee**: Attempt to escape (based on agility)

### Progression Tips
- Battle enemies to gain experience and gold
- Level up regularly to increase stats
- Advance cultivation realms for massive power boosts
- Unlock new locations by progressing through realms
- Build combo counter for increased damage
- Manage mana carefully during extended fights

## Cultivation Realms

1. **Mortal** - Starting realm
2. **Body Refining** - Begin cultivation
3. **Qi Condensation** - Unlocks Jade Mountain Sect
4. **Foundation Establishment** - Solid foundation
5. **Golden Core** - Unlocks new territories
6. **Nascent Soul** - Soul cultivation
7. **Soul Transformation** - Transform your essence
8. **Tribulation** - Face heavenly tribulation
9. **Immortal** - Become immortal (unlocks Immortal Plane)
10. **True Immortal** - True immortality
11. **God King** - Supreme power (unlocks Eternal Void)

## Character Classes

- **Warrior**: +5 STR, +3 VIT - Melee combat specialist
- **Mage**: +5 INT, +30 MP - Magical damage dealer
- **Assassin**: +5 AGI, +3 LUCK - High critical chance
- **Cultivator**: +3 INT, +3 VIT, +2 STR - Balanced growth
- **Demon Lord**: +4 STR, +4 INT, +50 HP - Powerful hybrid

## Dependencies

- `rand` - Random number generation for combat
- `serde` - Serialization framework
- `serde_json` - JSON support for future save/load features

## Future Enhancements

- Save/load game functionality
- More skills and abilities
- Crafting system
- Multiplayer arena battles
- Quest system
- NPC companions
- Equipment system with durability
- Advanced talent trees

## Story

In a world where immortals reign and demons lurk in shadows, you are born with an extraordinary destiny. From humble beginnings in a mortal village, you will rise through cultivation realms, defeat ancient evils, and ultimately challenge the heavens themselves.

Your path is one of defiance, power, and conquest. The world will tremble before your might.

Will you become the Supreme Ruler of All Existence?

---

**逆天神话 - Defy Heaven, Conquer All**
