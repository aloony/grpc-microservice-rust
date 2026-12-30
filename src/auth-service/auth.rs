use std::sync::Mutex;

use crate::models::*;
use hash_utils::{hash_password, verify_password};
use tonic::{Request, Response, Status};
use uuid::Uuid;

pub mod pb {
    // pb as in protobuf
    tonic::include_proto!("authentication.v1");
}

// Yes, I know that search in vecs is going to be O(n)
#[derive(Default)]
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
        let pb::SignInRequest { username, password } = request.into_inner();

        let user_id = {
            let users = self.users.lock().unwrap();
            // Same error for unknown user and wrong password: don't leak which usernames exist.
            users
                .iter()
                .find(|u| u.username == username && verify_password(&password, &u.password_hash))
                .map(|u| u.id)
                .ok_or_else(|| Status::unauthenticated("Invalid username or password"))?
        };

        let session_token = Uuid::new_v4().to_string();
        // Yeaah, we dont need salt for this, i know
        let token_hash =
            hash_password(&session_token).map_err(|_| Status::internal("Error during hashing"))?;
        self.sessions.lock().unwrap().push(Session {
            token_hash,
            user_id,
        });

        Ok(Response::new(pb::SignInResponse {
            user_id: user_id.to_string(),
            session_token,
        }))
    }

    async fn sign_out(
        &self,
        request: Request<pb::SignOutRequest>,
    ) -> Result<Response<pb::SignOutResponse>, Status> {
        let token = request.into_inner().session_token;

        // Yeah, yeah...
        let mut sessions = self.sessions.lock().unwrap();
        let idx = sessions
            .iter()
            .position(|s| verify_password(&token, &s.token_hash))
            .ok_or_else(|| Status::unauthenticated("Invalid session token"))?;
        sessions.remove(idx);

        Ok(Response::new(pb::SignOutResponse {}))
    }
}
