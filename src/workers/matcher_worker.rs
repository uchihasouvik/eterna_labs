use std::time::Duration;

use crate::{matchmaking::engine::run_matching_cycle, state::app_state::SharedState};

pub async fn start_worker(state: SharedState) {
    tokio::spawn(async move {
        loop {
            while run_matching_cycle(state.clone()) {}

            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });
}
