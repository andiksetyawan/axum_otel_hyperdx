use crate::models::User;
use crate::repositories::UserRepository;
use tracing::{info, instrument, warn};

pub struct UserService {
    repository: UserRepository,
}

impl UserService {
    pub fn new() -> Self {
        Self {
            repository: UserRepository::new(),
        }
    }

    #[instrument(skip(self))]
    pub async fn get_user_with_sessions(&self, user_id: u64) -> Result<(User, u32), String> {
        info!(user_id, "Processing user retrieval request");

        if user_id < 10 {
            warn!(user_id, "User ID below minimum threshold");
        }

        let user = self.repository.find_user_by_id(user_id).await?;

        let sessions = self.repository.count_user_sessions(user_id).await?;

        info!(
            user_id,
            username = %user.username,
            session_count = sessions,
            "User data and sessions retrieved successfully"
        );

        Ok((user, sessions))
    }
}
