use crate::models::User;
use tracing::{error, info, instrument, warn};

pub struct UserRepository;

impl UserRepository {
    pub fn new() -> Self {
        Self
    }

    #[instrument(skip(self))]
    pub async fn find_user_by_id(&self, user_id: u64) -> Result<User, String> {
        info!(user_id, "Querying database for user");

        // Simulasi database query latency
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // Simulasi data dari database
        if user_id == 0 {
            error!(user_id, "User ID cannot be zero");
            return Err("Invalid user ID".to_string());
        }

        if user_id > 1000 {
            warn!(user_id, "User not found in database");
            return Err("User not found".to_string());
        }

        info!(user_id, "User found successfully");
        Ok(User {
            id: user_id,
            username: format!("user_{}", user_id),
            email: format!("user_{}@example.com", user_id),
            status: "active".to_string(),
        })
    }

    #[instrument(skip(self))]
    pub async fn count_user_sessions(&self, user_id: u64) -> Result<u32, String> {
        info!(user_id, "Counting active sessions for user");

        tokio::time::sleep(tokio::time::Duration::from_millis(30)).await;

        let session_count = (user_id % 5) as u32;
        info!(user_id, session_count, "Session count retrieved");

        Ok(session_count)
    }
}
