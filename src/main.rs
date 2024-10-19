use std::{
    collections::HashMap,
    io,
    io::Write,
    iter::zip,
    time::{Duration, Instant},
    vec::Vec,
};

use log::debug;
use simplelog::{LevelFilter, SimpleLogger};

use crossterm::event::{
    read, Event, KeyCode,
    KeyCode::{Char, Enter},
    KeyEventKind,
};
// use serde_json::json;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct KeyEventTime {
    time: Duration,
    key_code: KeyCode,
    key_state: KeyEventKind,
}

fn main() -> std::io::Result<()> {
    let _ = SimpleLogger::init(LevelFilter::Info, simplelog::Config::default());
    let show_password = true;

    let mut database: HashMap<String, Vec<KeyEventTime>>;
    // this filename is in reality the filepath
    // TODO Change it to a standard location
    let database_filename = "database.json";
    match fs::read_to_string(database_filename) {
        Ok(database_contents_json_str) => {
            debug!("Using existing database: {database_contents_json_str}");
            database = serde_json::from_str(&database_contents_json_str).unwrap()
        }
        Err(e) => {
            debug!("{:?}", e);
            database = HashMap::new(); // TODO use real data/database TODO this is a security hole
            database.insert("admin".to_string(), Vec::new()); // TODO remove after using real data/database
        }
    };
    let username = get_username();
    let user_data = database.get(&username);
    match user_data {
        None => {
            // Create user if he doesn't exist
            // TODO security risk: should be totaly separated procedure with some authenticated autorization
            let user_record: Vec<KeyEventTime> = create_user(show_password);
            debug!("{:?}", user_record);
            let mut new_database = database.clone();
            let _ = new_database.insert(username.clone(), user_record);
            let serialized = serde_json::to_string(&new_database).unwrap();
            debug!("{}", serialized);
            fs::write(database_filename, serialized)?;
        }
        Some(data) => {
            debug!("user exist");
            if !data.is_empty() {
                debug!("DEBUG PASSWORD HINT: {:?}", data);
            }
            let measurement = aquire_measurement(show_password)?;
            let maximal_deviation = 500; // duration in milliseconds
            if *data == measurement {
                println!("You're in!");
            } else if data.len() == measurement.len()
                && data
                    .iter()
                    .zip(measurement.clone())
                    .filter(|(a, b)| {
                        (a.key_code != b.key_code)
                            || (a.key_state != b.key_state)
                            || ((a.time.as_millis() as i128 - (b.time.as_millis() as i128)).abs()
                                > maximal_deviation) // TODO more intelligence: use a standard deviation or a more complex IA model
                    })
                    .count()
                    == 0
            {
                println!("You're in!");
            } else {
                debug!("Couldn't login with current auth model");
                debug!("data:        {:?}", data);
                debug!("measurement: {:?}", measurement);
                println!("Don't impersonate people!");
            }
        }
    }
    Ok(())
}

fn create_user(show_password: bool) -> Vec<KeyEventTime> {
    // TODO multiple measurements for standard deviation or IA training
    println!("Creating new user");
    loop {
        if let Ok(measurement) = aquire_measurement(show_password) {
            return measurement;
        }
    }
}
fn get_username() -> String {
    print!("Please enter your name: ");
    io::stdout().flush().unwrap();

    let mut name = String::new();
    loop {
        match io::stdin().read_line(&mut name) {
            Ok(_) => break,
            Err(err) => println!("Could not parse input: {}, retrying", err),
        };
    }
    name.trim().to_string()
}

fn aquire_measurement(show_password: bool) -> Result<Vec<KeyEventTime>, std::io::Error> {
    //READ PASSWORD
    println!("Enter password");
    // NOTE from documentation: New line character will not be processed in raw mode therefore println! can’t be used, use write! instead
    // my observation: print can be used as can println but println won't emit the carriage retun \r
    crossterm::terminal::enable_raw_mode()?;

    let start = Instant::now();
    let mut keys_events = Vec::new();
    let mut times = Vec::new();
    loop {
        if let Event::Key(event) = read()? {
            match event.code {
                Char(char) => {
                    keys_events.push(event);
                    times.push(start.elapsed());
                    if show_password {
                        print!("{}", char);
                        io::stdout().flush().unwrap();
                    }
                }
                Enter => {
                    break;
                }
                _ => {} // TODO more than 20 cases including backspace, left/right arrows and more
            };
        }
    }
    crossterm::terminal::disable_raw_mode()?;
    println!();

    // POST PROCESS PASSWORD
    // This convert times from the input start to durations between key events
    let mut last_time = Duration::ZERO;
    let z = zip(times, keys_events.clone());
    let mut durations = Vec::new();
    let mut key_event_times = Vec::new();
    for (time, event) in z {
        let duration = time - last_time;
        durations.push(duration);
        last_time = time;
        let key_event_time = KeyEventTime {
            time: duration,
            key_code: event.code,
            key_state: event.kind,
        };
        // debug!("{:?}", key_event_time);
        key_event_times.push(key_event_time);
    }
    Ok(key_event_times)
}
