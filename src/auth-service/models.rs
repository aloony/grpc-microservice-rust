use uuid::Uuid;

pub struct User {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
}

pub struct Session {
    pub token_hash: String,
    pub user_id: Uuid,
}
