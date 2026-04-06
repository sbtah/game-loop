mod command;
mod game;

use std::io;
use std::sync::mpsc;
use std::thread::sleep;
use std::time::{Duration, SystemTime};
// use serde::{Serialize, Deserialize};
use command::Command;
use game::GameState;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const SAVE_FILE: &str = "save.json";
const TICK_RATE: Duration = Duration::from_millis(1000);

fn get_current_time() -> SystemTime {
    SystemTime::now()
}

fn run(rx: mpsc::Receiver<String>, running: Arc<AtomicBool>) {
    // Load GameState object
    let mut game_state: GameState = load_game().unwrap_or(GameState::new());
    game_state.needs_redraw = true;

    let mut last_start = get_current_time();
    let mut lag = Duration::from_millis(0);

    loop {
        if !running.load(Ordering::SeqCst) {
            save_game(&game_state);
            break;
        }
        let start = get_current_time();
        // println!("DEBUG `start`: {:#?}", start);
        let elapsed = start
            .duration_since(last_start)
            .expect("Clock went backwards");
        // println!("DEBUG `elapsed`: {:#?}", elapsed);
        last_start = start;
        // println!("DEBUG `elapsed`: {:#?}", elapsed);
        lag += elapsed;
        // println!("DEBUG `lag`: {:#?}", lag);

        process_input(&rx, &mut game_state);

        while lag >= TICK_RATE {
            update(&mut game_state);
            lag -= TICK_RATE;
        }

        render(&mut game_state, start);
    }
}

fn render(state: &mut GameState, start_time: SystemTime) {
    if state.needs_redraw {
        println!(
            "-- Game Tick {} | HP: {} | Pos: {:?} --",
            state.tics, state.health, state.position
        );
        println!("Commands: explore, build, move, save, quit");
        println!("Your command?: ");

        use std::io::Write;
        io::stdout().flush().unwrap();
        state.needs_redraw = false;
    }

    let frame_time = get_current_time()
        .duration_since(start_time)
        .expect("Clock went backwards");
    if frame_time < TICK_RATE {
        let time_to_sleep = TICK_RATE - frame_time;
        // println!("Render Sleeping: {:#?}", time_to_sleep);
        sleep(time_to_sleep)
    }
}

fn update(game_state: &mut GameState) {
    game_state.tics += 1;

    // Creating new Vector to release mutable borrow on GameState.
    // This wait we can pass it to save_game for example.
    let commands: Vec<Command> = game_state.pending_commands.drain(..).collect();
    for cmd in commands {
        match cmd {
            Command::Explore => {
                println!("Exploring!");
            }
            Command::Build => {
                println!("Building!");
            }
            Command::Move => {
                println!("DEBUG: Executing Move!");
            }
            Command::Wait => {
                println!("Waiting!");
            }
            Command::Quit => {
                println!("Quitting!");
                save_game(&game_state);
                std::process::exit(0);
            }
            Command::Error => {
                println!("ERROR: Command failed!");
            }
        }
        game_state.needs_redraw = true;
    }
}

fn process_input(rx: &mpsc::Receiver<String>, game_state: &mut GameState) {
    while let Ok(input) = rx.try_recv() {
        let input_command = Command::new(&input);
        println!(
            "DEBUG: Input command, pushing to queue: {:#?}",
            input_command
        );
        game_state.pending_commands.push(input_command)
    }
}

fn save_game(state: &GameState) {
    let json = serde_json::to_string_pretty(state).unwrap();
    fs::write(SAVE_FILE, json).unwrap();
    println!("Game saved.");
}

fn load_game() -> Option<GameState> {
    let data = fs::read_to_string(SAVE_FILE).ok()?;
    serde_json::from_str(&data).ok()
}

fn main() {
    // let time_launched = get_current_time();

    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        loop {
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            tx.send(input.trim().to_string()).unwrap();
        }
    });

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        println!("\nCtrl+C received, shutting down...");
        r.store(false, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl+C handler");

    run(rx, running);
}
