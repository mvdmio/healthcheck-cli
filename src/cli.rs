use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "healthcheck", version)]
#[command(about = "Command-line tool for the HealthCheck REST API. Every command prints JSON")]
#[command(
    long_about = "Command-line tool for the HealthCheck REST API. Every command prints JSON.\n\n\
    Exit codes: 0 success, 1 error, 2 usage mistake."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "Sign in through Auth in the browser, or with a device code, \
        and store the sign-in")]
    Login(LoginArgs),

    #[command(about = "End the stored sign-in at Auth and forget it. \
        HEALTHCHECK_TOKEN is not touched")]
    Logout,

    #[command(about = "Show the host, the credential in use, the User, \
        and the Account commands act in")]
    Status,

    #[command(subcommand)]
    #[command(about = "List the User's Accounts, or move the credential to another one")]
    Accounts(AccountsCommand),

    #[command(about = "Make one raw call to the REST API with the current credential")]
    Api(ApiArgs),

    #[command(about = "Print the Agent skill file: when and how to use this CLI, as Markdown")]
    Skill,
}

#[derive(Args)]
pub struct LoginArgs {
    #[arg(long)]
    #[arg(help = "Sign in with a code on another device instead of a browser on this one")]
    pub device: bool,
}

#[derive(Subcommand)]
pub enum AccountsCommand {
    #[command(about = "List every Account the User belongs to, the current one marked")]
    List,

    #[command(about = "Move the credential into another Account, for every later command")]
    Switch {
        #[arg(help = "The Account id, from `healthcheck accounts list`")]
        id: u64,
    },
}

#[derive(Args)]
pub struct ApiArgs {
    #[arg(help = "HTTP method, such as GET, POST, PUT, PATCH, or DELETE")]
    pub method: String,

    #[arg(help = "Path relative to the host, such as /api/v1/projects. \
        A query string rides in the path")]
    pub path: String,

    #[arg(long, value_name = "JSON|@FILE")]
    #[arg(help = "JSON request body, given inline or read from a file with @path")]
    pub body: Option<String>,

    #[arg(long, value_name = "PATH")]
    #[arg(help = "Write the response body to this file and print a summary instead")]
    pub out: Option<PathBuf>,
}
