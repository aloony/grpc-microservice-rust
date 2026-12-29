use tonic::transport::Server;

mod auth;
mod models;

use auth::AuthService;
use auth::pb::auth_service_server::AuthServiceServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "0.0.0.0:50051".parse()?;
    println!("auth gRPC server listening on {addr}");

    Server::builder()
        .add_service(AuthServiceServer::new(AuthService::default()))
        .serve(addr)
        .await?;
    Ok(())
}
