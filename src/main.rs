mod error;
mod config;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "solana")]
#[command(version, about = "Solana Wallet CLI")]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    New ,
    Address ,
    Balance ,
    Airdrop ,
    Send ,
    Config ,
    Tx , 
}

fn main() {
    let args = Args::parse();

    match args.command {
        Commands::Init => {
            println!("Initializing repository...");
            commands::init::execute();
        }

        Commands::Add { files } => {
            println!("Adding: {files:?}");
        }

        Commands::Commit { message } => {
            println!("Creating commit: {message}");
        }

        Commands::Log => {
            println!("Showing commit history...");
        }

        Commands::Status => {
            println!("Showing repository status...");
        }
        Commands::Pull =>{
            println!("Pulling repository")
        }
    }
}