use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct JoinQueueRequest {
    pub player_id: u64,
    pub rating: i32,
}

#[derive(Debug, Serialize)]
pub struct JoinQueueResponse {
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct MetricsResponse {
    pub waiting_players: usize,
    pub matches_created: u64,
    pub average_wait_time: u64,
}

#[derive(Debug, Serialize)]
pub struct MatchSummary {
    pub match_id: String,
    pub average_rating: i32,
}

#[derive(Debug, Serialize)]
pub struct MatchDetail {
    pub match_id: String,
    pub average_rating: i32,

    pub team_a_ratings: Vec<i32>,
    pub team_b_ratings: Vec<i32>,
}
