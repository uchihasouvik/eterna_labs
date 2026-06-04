use serde::{Deserialize, Serialize};

use super::player::Player;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameMatch {
    pub match_id: String,

    pub team_a: Vec<Player>,

    pub team_b: Vec<Player>,

    pub average_rating: i32,
}
