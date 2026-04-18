use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use serde::{Serialize, Deserialize};

#[derive(thiserror::Error, Debug)]
pub enum KvError {
    #[error("Key not found")]
    KeyNotFound,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}


pub type Result<T> = std::result::Result<T, KvError>;

pub struct KvStore {
    file: File,
    log_path: PathBuf,
    map: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug)]
enum Command {
    Set(String, String),
    Get(String),
    Rm(String),
}

impl KvStore {
    pub fn open(path: &Path) -> Result<KvStore> {
        let log_path = path.join("kvs.log");
        let file = OpenOptions::new().create(true).append(true).open(&log_path)?;
        let mut map: HashMap<String, String>= HashMap::new();
        let reader = BufReader::new(File::open(&log_path)?);

        for line in reader.lines() {
            let command: Command = serde_json::from_str(&line?)?;
            match command {
                Command::Set(k, v) => {
                    map.insert(k, v);
                },
                Command::Rm(k) => {
                    map.remove(&k);
                },
                _ => {}
            }
        }

        Ok(KvStore{file, log_path, map})
    }
    pub fn set(&mut self, key: String, value: String) -> Result<()> {
        self.map.insert(key.clone(), value.clone());
        let command = Command::Set(key, value);
        let serialize = serde_json::to_string(&command)?;
        writeln!(self.file, "{}", serialize)?;
        Ok(())
    }
    pub fn get(&self, key: String) -> Result<Option<String>> {
        match self.map.get(&key) {
            Some(value) => Ok(Some(value.clone())),
            None => Ok(None),
        }
    }
    pub fn remove(&mut self, key: String) -> Result<()> {
        let command = Command::Rm(key.clone());
        let serialize = serde_json::to_string(&command)?;
        writeln!(self.file, "{}", serialize)?;
        match self.map.remove(&key) {
            Some(_) => Ok(()),
            None => Err(KvError::KeyNotFound),
        }
    }
}

