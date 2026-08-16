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

    Balance {
        #[arg(short, long)]
        pubkey: Option<String>,
    },

    Airdrop {
        #[arg(default_value = "1")]
        amount: f64,

        #[arg(short, long)]
        pubkey: Option<String>,

        #[arg(short, long, default_value = "30")]
        wait: u64,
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

        Commands::Balance { pubkey } => handle_balance(pubkey).await?,
        Commands::Airdrop { amount, pubkey, wait } => handle_airdrop(amount, pubkey, wait).await?,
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

async fn handle_airdrop(
    amount: f64,
    pubkey_opt: Option<String>,
    max_wait: u64,
) -> AppResult<()> {
    // Validate amount
    if amount <= 0.0 {
        return Err(error::AppError::InvalidInput(
            "Amount must be greater than 0".to_string(),
        ));
    }

    if amount > 100.0 {
        return Err(error::AppError::InvalidInput(
            "Amount too large (devnet limit is ~100 SOL per airdrop)".to_string(),
        ));
    }

    // Determine which public key to airdrop to
    let pubkey_str = if let Some(pk) = pubkey_opt {
        pk
    } else {
        // Load default wallet and use its public key
        let wallet = Wallet::load_default()?;
        wallet.public_key_string()
    };

    // Load config to get RPC endpoint
    let config = config::load_config()?;

    // Create RPC client
    let client = rpc::SolanaClient::new(&config.rpc_url)?;

    // Check if RPC is online
    if !client.is_online() {
        return Err(error::AppError::RpcError(format!(
            "Cannot reach RPC endpoint: {}",
            config.rpc_url
        )));
    }

    // Convert amount to lamports
    let lamports = rpc::sol_to_lamports(amount);

    println!("Requesting {} SOL for {}", amount, pubkey_str);
    println!("RPC endpoint: {}", client.endpoint());
    println!("");

    // Request airdrop
    println!("⏳ Submitting airdrop request...");
    let signature = match client.request_airdrop(&pubkey_str, lamports) {
        Ok(sig) => {
            println!("✓ Airdrop submitted");
            println!("  Signature: {}", sig);
            sig
        }
        Err(e) => {
            return Err(e);
        }
    };

    println!("");
    println!("⏳ Waiting for confirmation (this may take 10-30 seconds)...");

    // Wait for confirmation
    match client.wait_for_airdrop(&signature, max_wait) {
        Ok(true) => {
            println!("✓ Airdrop confirmed!");
            println!("");

            // Show the new balance
            let new_balance = client.get_balance_sol(&pubkey_str)?;
            println!("New balance: {:.9} SOL", new_balance);

            Ok(())
        }
        Ok(false) => {
            // Timeout, but might still confirm later
            Err(error::AppError::RpcError(
                "Airdrop confirmation timed out. Transaction may still confirm.".to_string(),
            ))
        }
        Err(e) => Err(e),
    }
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
async fn handle_balance(pubkey_opt: Option<String>) -> AppResult<()> {
    // Determine which public key to check
    let pubkey_str = if let Some(pk) = pubkey_opt {
        pk
    } else {
        // Load default wallet and use its public key
        let wallet = Wallet::load_default()?;
        wallet.public_key_string()
    };

    // Load config to get RPC endpoint
    let config = config::load_config()?;

    // Create RPC client
    let client = rpc::SolanaClient::new(&config.rpc_url)?;

    // Check if RPC is online
    if !client.is_online() {
        return Err(error::AppError::RpcError(format!(
            "Cannot reach RPC endpoint: {}",
            config.rpc_url
        )));
    }

    // Query balance
    let balance_sol = client.get_balance_sol(&pubkey_str)?;

    println!("Address: {}", pubkey_str);
    println!("Balance: {:.9} SOL", balance_sol);
    println!("RPC:     {}", client.endpoint());

    Ok(())
}