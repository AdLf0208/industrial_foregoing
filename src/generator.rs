//! The shared rule of the mycelial generators' neighbour FE push
//! (`Titanium GeneratorTile.serverTick` at `f1f4dfe`).
//!
//! Upstream every generator tick ends by serving its six neighbours in
//! `Direction.values()` order: it peeks `extractEnergy(getExtractingEnergy(), true)`,
//! offers that to the neighbour's energy storage (`receiveEnergy(amount, false)`), and
//! takes out exactly what the neighbour accepted. The move of one side is therefore the
//! smallest of the buffer, the generator's extract limit and the room the neighbour
//! answers. The glue in [`crate::lib`] reads the game's own answers and calls this.

/// What one side's push moves: the smallest of the buffer, the generator's extract
/// limit and the room the neighbour answers, never negative.
pub fn side_move(buffer: i32, limit: i32, room: i32) -> i32 {
    buffer.min(limit).min(room).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_buffer_moves_nothing() {
        assert_eq!(side_move(0, 100_000, 10_000), 0);
    }

    #[test]
    fn a_side_takes_no_more_than_the_extract_limit() {
        assert_eq!(side_move(50_000, 1_000, 10_000), 1_000);
    }

    #[test]
    fn a_side_takes_no_more_than_the_neighbours_room() {
        assert_eq!(side_move(50_000, 100_000, 400), 400);
    }

    #[test]
    fn a_full_neighbour_moves_nothing() {
        assert_eq!(side_move(50_000, 100_000, 0), 0);
        assert_eq!(side_move(50_000, 100_000, -20), 0);
    }

    #[test]
    fn a_small_buffer_is_the_whole_move() {
        assert_eq!(side_move(160, 100_000, 10_000), 160);
    }
}
