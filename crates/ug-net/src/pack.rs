//! What is too big for one packet or comes from outside: lists cut to fit, the world in parts.

use crate::{LOOSE, words::Word};
use serde::Serialize;
use ug_contract::World;

/// Bytes of one part of a world, and how many parts there may be.
const PART: usize = 32 * 1024;
const PARTS: u16 = 2048;
/// A packed world may not unpack to more.
const UNPACKED: usize = 64 << 20;
/// What may go into a list of one packet; the rest is head and lengths.
pub(crate) const BUDGET: usize = LOOSE - 64;

/// Bytes on the wire; something that can't be written counts as too big.
pub(crate) fn size<T: Serialize>(t: &T) -> usize {
    postcard::to_stdvec(t).map_or(LOOSE, |v| v.len())
}
/// So many of these, from the beginning, fit into one packet.
pub(crate) fn fitting<'a, T: Serialize + 'a>(items: impl Iterator<Item = &'a T>) -> usize {
    let mut used = 0;
    items
        .take_while(|i| {
            used += size(i);
            used <= BUDGET
        })
        .count()
}
/// The words that carry this world, the state after turn `turn`.
pub(crate) fn world_words(w: &World, game: u32, turn: u32, mend: bool) -> Vec<Word> {
    let packed = miniz_oxide::deflate::compress_to_vec(&ug_level::save(w), 6);
    let of = packed.len().div_ceil(PART) as u16;
    packed
        .chunks(PART)
        .enumerate()
        .map(|(part, bytes)| Word::World { game, turn, mend, part: part as u16, of, bytes: bytes.to_vec() })
        .collect()
}

/// A world on its way in.
#[derive(Default)]
pub(crate) struct Assembly {
    /// Game and turn of the parts that are here.
    of: Option<(u32, u32)>,
    parts: Vec<Option<Vec<u8>>>,
    missing: usize,
}
impl Assembly {
    /// The turn of the world that is coming in.
    pub(crate) fn coming(&self, game: u32) -> Option<u32> {
        self.of.filter(|o| o.0 == game).map(|o| o.1)
    }
    /// Takes one part. With the last one the world, or `Err` when the whole is no world of that turn.
    pub(crate) fn add(&mut self, game: u32, turn: u32, part: u16, of: u16, bytes: Vec<u8>) -> Option<Result<World, ()>> {
        if of == 0 || of > PARTS || part >= of || bytes.len() > PART {
            return Some(Err(()));
        }
        if self.of != Some((game, turn)) || self.parts.len() != usize::from(of) {
            (self.of, self.parts, self.missing) = (Some((game, turn)), vec![None; usize::from(of)], usize::from(of));
        }
        let slot = &mut self.parts[usize::from(part)];
        if slot.is_none() {
            self.missing -= 1;
        }
        *slot = Some(bytes);
        if self.missing > 0 {
            return None;
        }
        let packed: Vec<u8> = std::mem::take(&mut self.parts).into_iter().flatten().flatten().collect();
        self.of = None;
        Some(unpack(&packed, turn))
    }
}
fn unpack(packed: &[u8], turn: u32) -> Result<World, ()> {
    let save = miniz_oxide::inflate::decompress_to_vec_with_limit(packed, UNPACKED).map_err(|_| ())?;
    let w = ug_level::load(&save).map_err(|_| ())?;
    // The world after that turn: at its last tick, or before it when the game was won on the way.
    let first = u64::from(turn) * u64::from(crate::TURN);
    let fits = u64::from(w.tick) > first && u64::from(w.tick) <= first + u64::from(crate::TURN);
    if fits { Ok(w) } else { Err(()) }
}
