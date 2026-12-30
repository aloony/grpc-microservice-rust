use std::env;

use tokio::time::{Duration, sleep};
use tonic::transport::Channel;
use uuid::Uuid;

use pb::auth_service_client::AuthServiceClient;
use pb::{SignInRequest, SignOutRequest, SignUpRequest};

pub mod pb {
    tonic::include_proto!("authentication.v1");
}

/// One full sign-up -> sign-in -> sign-out round trip with a throwaway user.
async fn check(client: &mut AuthServiceClient<Channel>) -> Result<(), tonic::Status> {
    let username = Uuid::new_v4().to_string();
    let password = Uuid::new_v4().to_string();

    client
        .sign_up(SignUpRequest {
            username: username.clone(),
            password: password.clone(),
        })
        .await?;
    println!("SIGN UP: ok");

    let session_token = client
        .sign_in(SignInRequest { username, password })
        .await?
        .into_inner()
        .session_token;
    println!("SIGN IN: ok");

    client.sign_out(SignOutRequest { session_token }).await?;
    println!("SIGN OUT: ok");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let auth_ip = env::var("AUTH_SERVICE_IP").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let mut client = AuthServiceClient::connect(format!("http://{auth_ip}:50051")).await?;

    loop {
        // A failed check is the thing we're monitoring: report it and keep looping.
        if let Err(status) = check(&mut client).await {
            println!("CHECK FAILED: {status}");
        }
        println!("--------------------------------------");
        sleep(Duration::from_secs(3)).await;
    }
}
