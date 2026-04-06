use super::Command;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct GameState {
    pub player_name: String,
    pub health: i32,
    pub position: (i32, i32),
    pub inventory: Vec<String>,
    pub tics: usize,
    pub needs_redraw: bool,
    #[serde(skip)]
    pub pending_commands: Vec<Command>,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            player_name: String::from("Bubu"),
            health: 100,
            position: (1, -1),
            inventory: vec![String::from("Shovel")],
            tics: 1,
            needs_redraw: true,
            pending_commands: vec![],
        }
    }
}
