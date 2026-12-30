//! The others at a shared table, one line each.

use super::Make;
use crate::{
    log::drawable,
    players::{Players, Row},
};
use ug_canvas::skin;
use ug_contract::{COLOURS, OWNERS};
use ug_view::net::words::{Seat, Who};

impl Make<'_> {
    /// Nothing alone, and nothing for computer keepers: only the people who sit at the table with me. The other person of my own
    /// dungeon comes first; I am not listed.
    pub fn players(&self, folded: bool) -> Option<Players> {
        let game = self.game;
        let me = game.me;
        let room = game.table.as_ref()?.room()?;
        let mut seats: Vec<&Seat> = room.seats.iter().filter(|s| (s.keeper, s.person) != (me, game.person)).collect();
        seats.sort_by_key(|s| s.keeper != me);
        let rows: Vec<Row> = seats
            .into_iter()
            .filter_map(|s| {
                let Who::Person { name, here, ping, .. } = &s.who else { return None };
                let k = s.keeper;
                let (state, state_ink) = if game.sim.company.is_out(k) {
                    (self.text("players.fallen"), skin::BAD)
                } else if *here {
                    (self.text("players.playing"), skin::GOOD)
                } else {
                    (self.text("players.away"), skin::GOLD)
                };
                let (stance, stance_ink) = if k == me {
                    (self.text("players.dungeon"), skin::GOOD)
                } else if game.sim.company.friends(me, k) {
                    (self.text("players.friend"), skin::GOOD)
                } else {
                    (self.text("players.foe"), skin::BAD)
                };
                let c = COLOURS.get(usize::from(k.0)).copied().unwrap_or(COLOURS[OWNERS - 1]);
                Some(Row {
                    colour: [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255],
                    name: drawable(name),
                    state,
                    state_ink,
                    stance,
                    stance_ink,
                    ping: if *ping > 0 { self.count("players.ping", *ping) } else { String::new() },
                })
            })
            .collect();
        (!rows.is_empty()).then(|| Players { title: self.text("players.title"), rows, folded })
    }
}
