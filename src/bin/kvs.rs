use std::path::Path;
use clap::{Parser, Subcommand};
use kvs::{KvError, KvStore, Result};

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Get { key: String },
    Set { key: String, value: String },
    Rm { key: String },
}

fn main() -> Result<()> {
    env_logger::init();
    let cli = Cli::parse();
    let mut store = KvStore::open(&std::env::current_dir()?).expect("open kvs.log");
    match cli.command {
        Commands::Get { key } => {
            match store.get(key).expect("get kv") {
                Some(value) => {
                    println!("{}", value);
                    Ok(())
                },
                None => {
                    println!("Key not found");
                    Ok(())
                }
            }
        }
        Commands::Set { key, value } => {
            store.set(key, value)
        }
        Commands::Rm { key } => {
            match store.remove(key) {
                Ok(_) => Ok(()),
                Err(KvError::KeyNotFound) => {
                    println!("Key not found");
                    Err(KvError::KeyNotFound)
                }
                Err(other) => Err(other),
            }
        }
    }
}
