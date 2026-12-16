use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "pg-migrate",
    author = "txltedxgod",
    version = "0.1.0",
    about = "Fast transactional schema migration tool for PostgreSQL"
)]
pub struct Cli {
    /// Database connection URL (e.g. postgres://user:pass@localhost:5432/dbname)
    #[arg(short, long, env = "DATABASE_URL")]
    pub url: Option<String>,

    /// Path to directory containing migration files (.sql)
    #[arg(short, long, default_value = "./migrations")]
    pub dir: PathBuf,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Run all pending forward migrations (up)
    Up,
    /// Rollback the most recently applied migration (down)
    Down,
    /// Display current migration status table
    Status,
    /// Create a new numbered migration pair file
    Create {
        /// Migration descriptive name (e.g. add_users_table)
        name: String,
    },
}

#[cfg(test)]
mod tests {
    use super::{Cli, Commands};
    use clap::Parser;

    #[test]
    fn test_create_command_does_not_require_url() {
        let cli = Cli::try_parse_from(["pg-migrate", "create", "add_users"])
            .expect("create should parse without --url");
        match cli.command {
            Commands::Create { name } => assert_eq!(name, "add_users"),
            _ => panic!("expected Create command"),
        }
    }

    #[test]
    fn test_up_command_accepts_optional_url() {
        let args = ["pg-migrate", "--url", "postgres://localhost:5432/db", "up"];
        let cli = Cli::try_parse_from(args).expect("up should parse with --url");
        assert_eq!(cli.url.as_deref(), Some("postgres://localhost:5432/db"));
        assert!(matches!(cli.command, Commands::Up));
    }
}
