use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub player_id: u64,

    pub rating: i32,

    pub joined_at: u64,
}
