use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "MyApp")]
#[command(version, about = "A CLI tool with subcommands", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new item
    Add {
        #[arg(required = true)]
        name: String,
    },
    /// Remove an item
    Remove {
        #[arg(required = true)]
        id: u32,
    },
    /// List all items
    List,
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Add { name } => {
            println!("Adding item: {}", name);
        }
        Commands::Remove { id } => {
            println!("Removing item with ID: {}", id);
        }
        Commands::List => {
            println!("Listing all items...");
        }
    }
}
