use axum::{Json, extract::State};

use chrono::Utc;

use crate::{
    matchmaking::bucket::bucket_id,
    models::{
        player::Player,
        requests::{JoinQueueRequest, JoinQueueResponse},
    },
    state::app_state::SharedState,
};

pub async fn join_queue(
    State(state): State<SharedState>,
    Json(payload): Json<JoinQueueRequest>,
) -> Json<JoinQueueResponse> {
    let player = Player {
        player_id: payload.player_id,
        rating: payload.rating,
        joined_at: Utc::now().timestamp() as u64,
    };

    let bucket = bucket_id(player.rating);

    state
        .waiting_players
        .insert(player.player_id, player.clone());

    state
        .rating_buckets
        .entry(bucket)
        .or_default()
        .push(player.player_id);

    Json(JoinQueueResponse {
        status: "queued".to_string(),
    })
}
