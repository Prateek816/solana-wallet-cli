mod config;
mod error;
mod wallet; 
mod rpc;   
mod tx;      

use clap::{Parser, Subcommand};
use error::AppResult;

#[derive(Parser)]
#[command(
    name = "solana-wallet-cli",
    about = "A simple CLI wallet for learning Solana (Devnet only)",
    version = "0.1.0"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    New {
        #[arg(short, long)]
        path: Option<String>,
    },

    Address,

    Balance,

    Airdrop {
        /// Amount of SOL to request (default: 1)
        #[arg(default_value = "1")]
        amount: f64,
    },

    Send {
        recipient: String,

        amount: f64,
    },

    Tx {
        signature: String,
    },

    Config {
        #[command(subcommand)]
        config_cmd: Option<ConfigCommands>,
    },
}

#[derive(Subcommand)]
enum ConfigCommands {
    Show,

    SetRpc { url: String },

    SetKeypair { path: String },
}

#[tokio::main]
async fn main() -> AppResult<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { path } => handle_new(path).await?,

        Commands::Address => handle_address().await?,

        Commands::Balance => {
            println!("TODO: Check balance");
        }
        Commands::Airdrop { amount } => {
            println!("TODO: Request airdrop of {} SOL", amount);
        }
        Commands::Send { recipient, amount } => {
            println!("TODO: Send {} SOL to {}", amount, recipient);
        }
        Commands::Tx { signature } => {
            println!("TODO: Inspect tx {}", signature);
        }
        Commands::Config { config_cmd } => {
            handle_config(config_cmd).await?;
        }
    }

    Ok(())
}

async fn handle_new(path: Option<String>) -> AppResult<()> {
    let save_path = if let Some(p) = path {
        p
    } else {
        let config = config::load_config()?;
        config.keypair_path
    };

    let expanded_path = config::expand_path(&save_path)?;
    if expanded_path.exists() {
        return Err(error::AppError::WalletError(
            format!("Keypair file already exists at: {}. Use --path to specify a different location.", save_path)
        ));
    }

    let mut wallet = Wallet::new();
    wallet.save_to_path(&save_path)?;

    let pubkey = wallet.public_key_string();
    let path_display = wallet.path().display();

    println!("✓ Wallet created successfully");
    println!("");
    println!("Public Address: {}", pubkey);
    println!("Keypair saved:  {}", path_display);
    println!("");
    println!("IMPORTANT: Keep your keypair file safe. Anyone with access to it can control this wallet.");
    println!("Do NOT share it. Do NOT commit it to git.");

    Ok(())
}

async fn handle_address() -> AppResult<()> {
    let wallet = Wallet::load_default()?;
    let pubkey = wallet.public_key_string();

    println!("{}", pubkey);

    Ok(())
}

async fn handle_config(cmd: Option<ConfigCommands>) -> AppResult<()> {
    match cmd {
        None | Some(ConfigCommands::Show) => {
            let cfg = config::load_config()?;
            println!("RPC URL:     {}", cfg.rpc_url);
            println!("Keypair:     {}", cfg.keypair_path);
            println!("Config file: {}", config::config_file_path()?.display());
        }
        Some(ConfigCommands::SetRpc { url }) => {
            let mut cfg = config::load_config()?;
            cfg.rpc_url = url.clone();
            config::save_config(&cfg)?;
            println!("✓ RPC endpoint set to: {}", url);
        }
        Some(ConfigCommands::SetKeypair { path }) => {
            let mut cfg = config::load_config()?;
            cfg.keypair_path = path.clone();
            config::save_config(&cfg)?;
            println!("✓ Keypair path set to: {}", path);
        }
    }
    Ok(())
}