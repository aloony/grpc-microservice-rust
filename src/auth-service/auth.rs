use std::sync::Mutex;

use crate::models::*;
use hash_utils::{hash_password, verify_password};
use sqlx::PgPool;
use tonic::{Request, Response, Status};
use uuid::Uuid;

pub mod pb {
    // pb as in protobuf
    tonic::include_proto!("authentication.v1");
}

// Yes, I know that search in vecs is going to be O(n)
pub struct AuthService {
    users: Mutex<Vec<User>>,
    sessions: Mutex<Vec<Session>>,
}

#[tonic::async_trait]
impl pb::auth_service_server::AuthService for AuthService {
    async fn sign_up(
        &self,
        request: Request<pb::SignUpRequest>,
    ) -> Result<Response<pb::SignUpResponse>, Status> {
        let pb::SignUpRequest { username, password } = request.into_inner();

        let mut users = self.users.lock().unwrap();
        if let Some(_) = users.iter().find(|u| u.username == username) {
            Err(Status::invalid_argument("User already exists"))
        } else {
            let password_hash =
                hash_password(&password).map_err(|_| Status::internal("Error during hashing"))?;
            let user = User {
                id: Uuid::new_v4(),
                username,
                password_hash,
            };
            users.push(user);

            Ok(Response::new(pb::SignUpResponse {}))
        }
    }

    async fn sign_in(
        &self,
        request: Request<pb::SignInRequest>,
    ) -> Result<Response<pb::SignInResponse>, Status> {
    }

    async fn sign_out(
        &self,
        request: Request<pb::SignOutRequest>,
    ) -> Result<Response<pb::SignOutResponse>, Status> {
    }
}
