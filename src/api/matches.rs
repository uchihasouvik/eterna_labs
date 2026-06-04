use axum::{Json, extract::State};

use crate::{
    models::requests::{MatchDetail, MatchSummary},
    state::app_state::SharedState,
};

pub async fn get_matches(State(state): State<SharedState>) -> Json<Vec<MatchSummary>> {
    let matches = state
        .matches
        .iter()
        .map(|entry| {
            let game = entry.value();

            MatchSummary {
                match_id: game.match_id.clone(),

                average_rating: game.average_rating,
            }
        })
        .collect::<Vec<_>>();

    Json(matches)
}

pub async fn get_match_details(State(state): State<SharedState>) -> Json<Vec<MatchDetail>> {
    let matches = state
        .matches
        .iter()
        .map(|entry| {
            let game = entry.value();

            MatchDetail {
                match_id: game.match_id.clone(),

                average_rating: game.average_rating,

                team_a_ratings: game.team_a.iter().map(|p| p.rating).collect(),

                team_b_ratings: game.team_b.iter().map(|p| p.rating).collect(),
            }
        })
        .collect::<Vec<_>>();

    Json(matches)
}
