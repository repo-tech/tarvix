//! TARVIX CLI — command-line interface.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use tarvix_core::TarvixResult;

/// TARVIX CLI.
#[derive(Parser, Debug)]
#[command(author, version, about = "TARVIX Framework CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    New { name: String },
    Dev,
    Run,
    Routes,
    Makemigrations,
    Migrate,
    Test,
}

pub fn run() -> TarvixResult<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::New { name } => {
            println!("Creating new project: {}", name);
            Ok(())
        }
        Commands::Dev => {
            println!("Starting development server...");
            Ok(())
        }
        Commands::Run => {
            println!("Running application...");
            Ok(())
        }
        Commands::Routes => {
            println!("Listing routes...");
            Ok(())
        }
        Commands::Makemigrations => {
            println!("Generating migrations...");
            Ok(())
        }
        Commands::Migrate => {
            println!("Running migrations...");
            Ok(())
        }
        Commands::Test => {
            println!("Running tests...");
            Ok(())
        }
    }
}
