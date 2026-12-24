use csv::{ReaderBuilder, StringRecord, Trim};
use std::collections::HashMap;
use std::fs;
use std::io::stdin;

const FILENAME: &str = "history.csv";
const FIRST_TAG: &str = "INICIO";

struct StoryEntry {
    kind: String,
    tag: String,
    text: String,
    health: i32,
    options: Vec<StoryEntry>,
}

impl StoryEntry {
    fn new(row: StringRecord) -> StoryEntry {
        let health = row.get(3).unwrap().parse().unwrap_or(0);

        StoryEntry {
            kind: row.get(0).unwrap().to_string(),
            tag: row.get(1).unwrap().to_string(),
            text: row.get(2).unwrap().to_string(),
            health,
            options: vec![],
        }
    }
}

fn load_story() -> HashMap<String, StoryEntry> {
    let mut story: HashMap<String, StoryEntry> = HashMap::new();
    let mut last_tag = String::new();

    let content = fs::read_to_string(FILENAME).unwrap();
    let mut reader = ReaderBuilder::new()
        .delimiter(b';')
        .trim(Trim::All)
        .from_reader(content.as_bytes());

    for result in reader.records() {
        let entry = StoryEntry::new(result.unwrap());

        if entry.kind == "SITUACION" {
            last_tag = entry.tag.clone();
            story.insert(entry.tag.clone(), entry);
        } else if entry.kind == "OPCION" {
            if let Some(situation) = story.get_mut(&last_tag) {
                situation.options.push(entry);
            }
        }
    }

    story
}

fn main() {
    let story = load_story();
    let mut health = 100;
    let mut current_tag = FIRST_TAG;

    while let Some(situation) = story.get(current_tag) {
        health += situation.health;

        println!("Tienes {health} puntos de vida");
        println!("{}", situation.text);

        if health <= 0 {
            println!("Has perdido :(");
            break;
        }

        if situation.options.is_empty() {
            break;
        }

        for (i, option) in situation.options.iter().enumerate() {
            println!("{} {}", i, option.text);
        }

        // Ask again until the choice is valid, without reapplying the health change.
        let chosen_option = loop {
            let mut selection = String::new();
            // Zero bytes read means the input was closed.
            if stdin().read_line(&mut selection).unwrap() == 0 {
                return;
            }

            let index = selection.trim().parse::<usize>().ok();

            match index.and_then(|i| situation.options.get(i)) {
                Some(option) => break option,
                None => println!("Comando no valido"),
            }
        };

        current_tag = &chosen_option.tag;
        println!();
    }
}
