/// Struct representing a
#[derive(Debug)]
pub enum Command {
    Explore,
    Build,
    Move,
    Wait,
    Save,
    Load,
    Quit,
}

impl Command {
    pub fn new(received: &str) -> Self {
        match received {
            "explore" => Command::Explore,
            "build" => Command::Build,
            "move" => Command::Move,
            "save" => Command::Save,
            "load" => Command::Load,
            "quit" => Command::Quit,
            _ => Command::Wait,
        }
    }
}
