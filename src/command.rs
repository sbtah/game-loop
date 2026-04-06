/// Representation of commands that are recognized by the game.
#[derive(Debug)]
pub enum Command {
    Explore,
    Build,
    Move,
    Wait,
    Quit,
    Error,
}

impl Command {
    pub fn new(received: &str) -> Self {
        match received {
            "explore" => Command::Explore,
            "build" => Command::Build,
            "move" => Command::Move,
            "wait" => Command::Wait,
            "quit" => Command::Quit,
            _ => Command::Error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_explore() {
        let cmd = Command::new("explore");
        assert!(matches!(cmd, Command::Explore))
    }
}
