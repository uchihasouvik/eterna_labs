use crate::models::player::Player;

pub fn create_balanced_teams(mut players: Vec<Player>) -> (Vec<Player>, Vec<Player>) {
    players.sort_by_key(|p| p.rating);

    let mut team_a = Vec::new();
    let mut team_b = Vec::new();

    for (idx, player) in players.into_iter().enumerate() {
        match idx % 4 {
            0 | 3 => team_a.push(player),

            _ => team_b.push(player),
        }
    }

    (team_a, team_b)
}

pub fn average_rating(players: &[Player]) -> i32 {
    if players.is_empty() {
        return 0;
    }

    players.iter().map(|p| p.rating).sum::<i32>() / players.len() as i32
}
