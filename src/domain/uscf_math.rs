//! US Chess rating arithmetic, ported from the calculator published by US Chess.
//!
//! Results match the original, including its JavaScript-style rounding.

/// Players with this many prior games or fewer are provisional.
const PROVISIONAL_GAMES: u32 = 8;

/// The rating after an event, or `None` if it cannot be computed.
///
/// `old_rating` is required once `prior_games` is non-zero. For an unrated
/// player without one, a starting rating is derived from `age`.
pub fn new_rating(
    prior_games: u32,
    old_rating: Option<u32>,
    age: Option<u32>,
    dual: bool,
    score: f64,
    opponents: &[u32],
) -> Option<i64> {
    // The rating the calculation starts from.
    let old = match old_rating {
        Some(rating) => f64::from(rating),
        None if prior_games == 0 => seed_rating(age),
        None => return None,
    };

    // Each opponent's rating stands for one game in this event.
    let games = opponents.len();

    // Provisional players: average the old rating with this event's
    // performance rating, weighting each by its number of games.
    if prior_games <= PROVISIONAL_GAMES {
        let prior = f64::from(prior_games);
        let total = prior + games as f64;
        if total == 0.0 {
            return None;
        }
        let performance = performance_rating(false, score, opponents) as f64;

        // A first-time player's perfect or zero score must not move the
        // estimate the wrong way past the seeded rating.
        let keeps_seed = prior_games == 0
            && ((score == 0.0 && old < performance)
                || (score == games as f64 && old > performance));
        let rating = if keeps_seed {
            old
        } else {
            (prior * old + games as f64 * performance) / total
        };
        return Some(js_round(rating));
    }

    // Established players: move by K times the amount the score beat or missed
    // expectation, plus any bonus for an unusually good result.
    let expected = expected_score(old, opponents);
    let k = compute_k(old, prior_games, games, dual);
    let rating = old + k * (score - expected) + compute_bonus(score, expected, k, games);

    // Round away from the old rating.
    let nudge = if old < rating { 0.4999 } else { -0.4999 };
    Some(js_round(rating + nudge))
}

/// Estimates a performance rating from a score against `opponents`.
///
/// Established players use the logistic expectation; others use a linear one
/// capped at 400 points either side.
pub fn performance_rating(established: bool, score: f64, opponents: &[u32]) -> i64 {
    // A zero or perfect score has no finite logistic solution, so it is always
    // treated with the linear model and then adjusted below.
    let count = opponents.len() as f64;
    let extreme = score.abs() < 0.001 || (count - score).abs() < 0.001;
    let established = established && !extreme;

    // Bisect for the rating whose expected score equals the actual score.
    let (mut low, mut high) = (0.0_f64, 4000.0_f64);
    let (mut previous, mut estimate) = (0.0_f64, 4000.0_f64);

    // Stop once successive estimates agree to within a tenth of a point. The
    // search stays between 0 and 4000.
    while (estimate - previous).abs() > 0.1 {
        let expected = if established {
            expected_score(estimate, opponents)
        } else {
            opponents
                .iter()
                .map(|&opponent| linear_expectation(estimate - f64::from(opponent)))
                .sum()
        };
        previous = estimate;
        if expected > score {
            high = estimate;
            estimate = (estimate + low) / 2.0;
        } else {
            low = estimate;
            estimate = (estimate + high) / 2.0;
        }
    }

    // The linear model is flat beyond 400 points, so many ratings fit a zero or
    // perfect score. Pin it to 400 below the weakest opponent (but at least
    // 100), or 400 above the strongest (but at most 2700).
    if !established {
        if score.abs() < 0.001 {
            let weakest = opponents.iter().min().map_or(4000.0, |&r| f64::from(r));
            estimate = (weakest - 400.0).max(100.0);
        } else if (count - score).abs() < 0.001 {
            let strongest = opponents.iter().max().map_or(0.0, |&r| f64::from(r));
            estimate = (strongest + 400.0).min(2700.0);
        }
    }

    js_round(estimate)
}

/// The K-factor to two decimals; `None` for unrated or provisional players.
pub fn display_k(
    prior_games: u32,
    old_rating: Option<u32>,
    dual: bool,
    games: usize,
) -> Option<f64> {
    // An unrated player has no K-factor.
    let old = f64::from(old_rating?);
    (prior_games > PROVISIONAL_GAMES)
        .then(|| two_decimals(compute_k(old, prior_games, games, dual)))
}

/// The bonus to two decimals; `None` for unrated or provisional players and
/// for events shorter than three games.
pub fn display_bonus(
    prior_games: u32,
    old_rating: Option<u32>,
    dual: bool,
    score: f64,
    opponents: &[u32],
) -> Option<f64> {
    let old = f64::from(old_rating?);
    let games = opponents.len();
    if prior_games <= PROVISIONAL_GAMES || games < 3 {
        return None;
    }
    let k = compute_k(old, prior_games, games, dual);
    let bonus = compute_bonus(score, expected_score(old, opponents), k, games);
    Some(two_decimals(bonus))
}

/// The starting rating for a player with no history.
fn seed_rating(age: Option<u32>) -> f64 {
    age.map_or(750.0, |age| 300.0 + 50.0 * f64::from(age.clamp(4, 20)))
}

/// The logistic expected score of a player rated `rating` against `opponents`.
fn expected_score(rating: f64, opponents: &[u32]) -> f64 {
    opponents
        .iter()
        .map(|&opponent| 1.0 / (10_f64.powf((f64::from(opponent) - rating) / 400.0) + 1.0))
        .sum()
}

/// The effective K-factor; `dual` applies the dual-rating reduction.
fn compute_k(old_rating: f64, prior_games: u32, games: usize, dual: bool) -> f64 {
    // The "effective number of games" behind the old rating: a cap that grows
    // with the rating up to 50, and never more than the games actually played.
    let effective_prior = if old_rating < 2355.0 {
        50.0 / (0.662 + (2569.0 - old_rating).powi(2) * 0.000_007_39).sqrt()
    } else {
        50.0
    }
    .min(f64::from(prior_games));

    // The more games behind a rating, the less one event moves it.
    let k = 800.0 / (effective_prior + games as f64);

    // Dual-rated events move strong players less: the multiplier falls
    // linearly from 1 at 2200 to 1/4 at 2500 and above.
    match old_rating {
        _ if !dual => k,
        r if r < 2200.0 => k,
        r if r >= 2500.0 => k / 4.0,
        r => (6.5 - 0.0025 * r) * k,
    }
}

/// Extra points for beating expectation by a wide margin.
///
/// Only the gain above a threshold counts, and the threshold grows with the
/// square root of the number of games. Events under three games earn nothing.
fn compute_bonus(score: f64, expected: f64, k: f64, games: usize) -> f64 {
    if games < 3 {
        return 0.0;
    }
    let threshold = 10.0 * (games.max(4) as f64).sqrt();
    (k * (score - expected) - threshold).max(0.0)
}

/// JavaScript's `Math.round`: ties go toward positive infinity.
fn js_round(value: f64) -> i64 {
    (value + 0.5).floor() as i64
}

/// Expected score of one game under the provisional model, where `difference`
/// is the player's rating minus the opponent's. It runs from 0 at 400 points
/// below to 1 at 400 points above.
fn linear_expectation(difference: f64) -> f64 {
    (0.5 + difference / 800.0).clamp(0.0, 1.0)
}

/// Rounds to two decimal places, for display.
fn two_decimals(value: f64) -> f64 {
    js_round(100.0 * value) as f64 / 100.0
}

#[cfg(test)]
mod tests {
    // Expected values were produced by the original Python implementation.
    use super::*;

    /// Opponent ratings shared by the tests.
    const FIELD: [u32; 4] = [1500, 1600, 1400, 1700];

    #[test]
    fn new_rating_for_provisional_players() {
        let rate = |prior, old, age, score| new_rating(prior, old, age, false, score, &FIELD);
        assert_eq!(rate(0, None, None, 2.0), Some(1550));
        assert_eq!(rate(0, None, Some(10), 4.0), Some(2100));
        assert_eq!(rate(0, None, Some(25), 0.0), Some(1000));
        assert_eq!(rate(5, Some(1500), None, 2.5), Some(1567));
        assert_eq!(rate(8, Some(1800), None, 4.0), Some(1900));
    }

    #[test]
    fn new_rating_for_established_players() {
        let rate =
            |prior, old, dual, score| new_rating(prior, Some(old), None, dual, score, &FIELD);
        assert_eq!(rate(20, 1500, false, 3.0), Some(1578));
        assert_eq!(rate(50, 2300, true, 3.5), Some(2294));
        assert_eq!(rate(50, 2600, true, 1.0), Some(2588));
        assert_eq!(rate(100, 1500, false, 0.0), Some(1432));
    }

    #[test]
    fn new_rating_needs_an_old_rating_after_the_first_game() {
        assert_eq!(new_rating(5, None, None, false, 1.0, &FIELD), None);
        assert_eq!(new_rating(0, None, None, false, 0.0, &[]), None);
    }

    #[test]
    fn performance_ratings() {
        for (established, score, expected) in [
            (false, 0.0, 1000),
            (false, 4.0, 2100),
            (false, 2.5, 1650),
            (true, 2.5, 1648),
            (true, 0.0, 1000),
            (true, 4.0, 2100),
            (true, 3.0, 1758),
        ] {
            assert_eq!(performance_rating(established, score, &FIELD), expected);
        }
    }

    #[test]
    fn k_and_bonus_for_display() {
        assert_eq!(display_k(20, Some(1500), false, 4), Some(38.89));
        assert_eq!(display_k(50, Some(2300), true, 4), Some(12.07));
        assert_eq!(display_k(50, Some(2600), true, 4), Some(3.7));
        assert_eq!(display_k(8, Some(1500), false, 4), None);
        assert_eq!(
            display_bonus(20, Some(1500), false, 3.0, &FIELD),
            Some(29.0)
        );
        assert_eq!(
            display_bonus(100, Some(1500), false, 0.0, &FIELD),
            Some(0.0)
        );
        assert_eq!(
            display_bonus(20, Some(1500), false, 1.0, &[1500, 1600]),
            None
        );
        assert_eq!(display_bonus(20, None, false, 3.0, &FIELD), None);
    }
}
