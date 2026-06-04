use axum::{Json, extract::State};

use std::sync::atomic::Ordering;

use crate::{models::requests::MetricsResponse, state::app_state::SharedState};

pub async fn get_metrics(State(state): State<SharedState>) -> Json<MetricsResponse> {
    let matches_created = state.matches_created.load(Ordering::Relaxed);

    Json(MetricsResponse {
        waiting_players: state.waiting_players.len(),

        matches_created,

        average_wait_time: state.average_wait_time(),
    })
}
