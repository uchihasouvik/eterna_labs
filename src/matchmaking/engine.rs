use chrono::Utc;
use uuid::Uuid;

use crate::{
    matchmaking::{
        balancing::{average_rating, create_balanced_teams},
        bucket::bucket_id,
        relaxation::allowed_range,
    },
    models::{game_match::GameMatch, player::Player},
    state::app_state::SharedState,
};

pub fn run_matching_cycle(state: SharedState) -> bool {
    let bucket_keys: Vec<i32> = state
        .rating_buckets
        .iter()
        .map(|entry| *entry.key())
        .collect();

    let now = Utc::now().timestamp() as u64;

    for bucket in bucket_keys {
        let mut candidate_ids = Vec::<u64>::new();

        /*
         * Search nearby buckets
         */
        let search_radius = 2;

        let neighbours = (bucket - search_radius..bucket + search_radius + 1).collect::<Vec<_>>();

        for neighbour in neighbours {
            if let Some(players) = state.rating_buckets.get(&neighbour) {
                candidate_ids.extend(players.iter().copied());
            }
        }

        if candidate_ids.len() < 10 {
            continue;
        }

        /*
         * Convert ids -> players
         */
        let mut candidates = Vec::<Player>::new();

        for player_id in candidate_ids {
            if let Some(player) = state.waiting_players.get(&player_id) {
                candidates.push(player.clone());
            }
        }

        if candidates.len() < 10 {
            continue;
        }

        /*
         * Sort candidates by rating
         */
        candidates.sort_by_key(|p| p.rating);

        if candidates.len() < 10 {
            continue;
        }

        /*
         * Find best window of 10 players
         * with smallest rating spread
         */
        let mut best_start = 0usize;
        let mut best_spread = i32::MAX;

        for start in 0..=(candidates.len() - 10) {
            let min_rating = candidates[start].rating;

            let max_rating = candidates[start + 9].rating;

            let spread = max_rating - min_rating;

            if spread < best_spread {
                best_spread = spread;

                best_start = start;
            }
        }

        /*
         * Select best group
         */
        let selected_players = candidates[best_start..best_start + 10].to_vec();

        /*
         * Optional constraint relaxation
         */
        let oldest_wait = selected_players
            .iter()
            .map(|p| now - p.joined_at)
            .max()
            .unwrap_or(0);

        let allowed_spread = allowed_range(oldest_wait) * 2;

        if best_spread > allowed_spread {
            continue;
        }

        /*
         * Remove matched players
         */
        for player in &selected_players {
            state.waiting_players.remove(&player.player_id);

            let bucket = bucket_id(player.rating);

            if let Some(mut ids) = state.rating_buckets.get_mut(&bucket) {
                ids.retain(|id| *id != player.player_id);
            }

            let wait_time = now - player.joined_at;

            state.add_wait_time(wait_time);
        }

        /*
         * Team balancing
         */
        let (team_a, team_b) = create_balanced_teams(selected_players.clone());

        let game = GameMatch {
            match_id: Uuid::new_v4().to_string(),

            average_rating: average_rating(&selected_players),

            team_a,

            team_b,
        };

        state.matches.insert(game.match_id.clone(), game);

        state.increment_matches();

        return true;
    }

    false
}
