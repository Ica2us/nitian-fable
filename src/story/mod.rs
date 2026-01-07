use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryEvent {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StoryArc {
    MortalBeginnings,
    RiseOfCultivator,
    DemonSlayer,
    ImmortalAscension,
    HeavenlyConquest,
    WorldDomination,
}

pub struct StoryManager {
    pub current_arc: StoryArc,
    pub events: Vec<StoryEvent>,
    pub achievements: Vec<String>,
}

impl StoryManager {
    pub fn new() -> Self {
        let events = vec![
            StoryEvent {
                id: 1,
                title: String::from("The Awakening"),
                description: String::from("You discover your extraordinary potential in a simple village. Your journey to conquer the world begins."),
                completed: true,
            },
            StoryEvent {
                id: 2,
                title: String::from("First Steps"),
                description: String::from("Defeat your first enemy and prove your worth."),
                completed: false,
            },
            StoryEvent {
                id: 3,
                title: String::from("The Path of Cultivation"),
                description: String::from("Reach the Qi Condensation realm and join a cultivation sect."),
                completed: false,
            },
            StoryEvent {
                id: 4,
                title: String::from("Demon Scourge"),
                description: String::from("Venture into demon territory and conquer the Crimson Wastelands."),
                completed: false,
            },
            StoryEvent {
                id: 5,
                title: String::from("Ancient Secrets"),
                description: String::from("Unlock the mysteries of the Forgotten Temple."),
                completed: false,
            },
            StoryEvent {
                id: 6,
                title: String::from("Immortal Ascension"),
                description: String::from("Break through to the Immortal realm and challenge the heavens."),
                completed: false,
            },
            StoryEvent {
                id: 7,
                title: String::from("Defying Heaven"),
                description: String::from("Storm the Nine Heavens Palace and defeat the Heavenly Emperor."),
                completed: false,
            },
            StoryEvent {
                id: 8,
                title: String::from("World Conqueror"),
                description: String::from("Conquer all realms and become the supreme ruler of existence."),
                completed: false,
            },
        ];

        StoryManager {
            current_arc: StoryArc::MortalBeginnings,
            events,
            achievements: Vec::new(),
        }
    }

    pub fn complete_event(&mut self, event_id: u32) -> Option<String> {
        if let Some(event) = self.events.iter_mut().find(|e| e.id == event_id) {
            if !event.completed {
                event.completed = true;
                return Some(format!("Story Event Completed: {}", event.title));
            }
        }
        None
    }

    pub fn progress_arc(&mut self) -> String {
        use StoryArc::*;

        let next_arc = match self.current_arc {
            MortalBeginnings => RiseOfCultivator,
            RiseOfCultivator => DemonSlayer,
            DemonSlayer => ImmortalAscension,
            ImmortalAscension => HeavenlyConquest,
            HeavenlyConquest => WorldDomination,
            WorldDomination => return String::from("You have conquered all!"),
        };

        self.current_arc = next_arc;
        format!("Story Arc Advanced: {:?}", self.current_arc)
    }

    pub fn add_achievement(&mut self, achievement: String) {
        if !self.achievements.contains(&achievement) {
            self.achievements.push(achievement);
        }
    }

    pub fn get_current_events(&self) -> Vec<&StoryEvent> {
        self.events.iter().filter(|e| !e.completed).collect()
    }

    pub fn get_completed_events(&self) -> Vec<&StoryEvent> {
        self.events.iter().filter(|e| e.completed).collect()
    }

    pub fn display_intro(&self) -> String {
        format!(
            r#"
╔═══════════════════════════════════════════════════════════╗
║                                                           ║
║              逆天神话 - NITIAN FABLE                      ║
║           Heaven-Defying Legend                           ║
║                                                           ║
╚═══════════════════════════════════════════════════════════╝

In a world where immortals reign and demons lurk in shadows,
you are born with an extraordinary destiny.

From humble beginnings in a mortal village, you will rise
through cultivation realms, defeat ancient evils, and
ultimately challenge the heavens themselves.

Your path is one of defiance, power, and conquest.
The world will tremble before your might.

Will you become the Supreme Ruler of All Existence?

Your legend begins now...
"#
        )
    }
}
