use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

static JOURNAL: OnceLock<Mutex<File>> = OnceLock::new();

/// Sends what the gallery says, and the log, to a file: under Windows an optimised build has no console.
pub fn open(path: Option<&Path>) {
    let mut logger =
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn"));
    if let Some(path) = path {
        let file = File::create(path).expect("the journal file");
        let copy = file.try_clone().expect("the journal file");
        logger.target(env_logger::Target::Pipe(Box::new(copy)));
        let _ = JOURNAL.set(Mutex::new(file));
    }
    logger.init();
}

pub fn say(line: &str) {
    match JOURNAL.get() {
        Some(file) => {
            let mut file = file.lock().unwrap();
            let _ = writeln!(file, "{line}");
            let _ = file.flush();
        }
        None => println!("{line}"),
    }
}
