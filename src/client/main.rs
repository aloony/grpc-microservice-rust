use std::env;

use clap::{Parser, Subcommand};

use pb::auth_service_client::AuthServiceClient;
use pb::{SignInRequest, SignOutRequest, SignUpRequest};

pub mod pb {
    tonic::include_proto!("authentication.v1");
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    SignIn {
        #[arg(short, long)]
        username: String,
        #[arg(short, long)]
        password: String,
    },
    SignUp {
        #[arg(short, long)]
        username: String,
        #[arg(short, long)]
        password: String,
    },
    SignOut {
        #[arg(short, long)]
        session_token: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse first so `--help` and bad args work without a running server.
    let cli = Cli::parse();

    let auth_ip = env::var("AUTH_SERVICE_IP").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let mut client = AuthServiceClient::connect(format!("http://{auth_ip}:50051")).await?;

    match cli.command {
        Commands::SignIn { username, password } => {
            let res = client.sign_in(SignInRequest { username, password }).await?;
            println!("{:?}", res.into_inner());
        }
        Commands::SignUp { username, password } => {
            let res = client.sign_up(SignUpRequest { username, password }).await?;
            println!("{:?}", res.into_inner());
        }
        Commands::SignOut { session_token } => {
            let res = client.sign_out(SignOutRequest { session_token }).await?;
            println!("{:?}", res.into_inner());
        }
    }
    Ok(())
}
