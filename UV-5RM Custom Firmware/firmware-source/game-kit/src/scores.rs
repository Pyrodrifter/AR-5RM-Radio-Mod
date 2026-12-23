//! High scores, kept in the last 4 KB sector of the pack's own app slot.
//!
//! Records are appended (8 bytes each, 512 per sector). The sector is erased
//! and rewritten only when it fills, so flash wear stays tiny. The pack finds
//! its slot by its name in the package header, and leaves the sector alone if
//! its own code reaches into it. Reinstalling the pack clears the scores,
//! because the installer erases the whole slot.
use bf5rh_abi::Api;

const SLOT_BASE: u32 = 0x14_C000;
const SLOT_SIZE: u32 = 0x8000;
const SLOT_COUNT: u32 = 9;
const SECTOR: u32 = 0x1000;
/// Offset of the score sector inside the slot.
pub const AREA: u32 = SLOT_SIZE - SECTOR;
const REC: u32 = 8;
const MAGIC: u8 = 0xA5;
/// Score ids are 1..IDS; 0 is unused.
#[cfg(not(games_app))]
pub const IDS: usize = 4;
#[cfg(games_app)]
pub const IDS: usize = 16;
/// One bit for each id.
#[cfg(not(games_app))]
pub type Have = u8;
#[cfg(games_app)]
pub type Have = u16;

/// The name and score id to use. In GAMES every pack's games share one slot.
#[inline(always)]
fn place(pkg: &[u8], id: u8) -> (&[u8], u8) {
    if cfg!(games_app) { (b"GAMES", id + crate::FIRST) } else { (pkg, id) }
}

fn le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Address of this pack's score sector, if its slot is found and safe to use.
fn find(api: &Api, pkg: &[u8]) -> Option<u32> {
    for slot in 0..SLOT_COUNT {
        let base = SLOT_BASE + slot * SLOT_SIZE;
        let mut h = [0u8; 108];
        if !(api.nor_read)(base, h.as_mut_ptr(), h.len() as u32) || &h[..4] != b"OVL1" {
            continue;
        }
        let name = &h[12..28];
        if pkg.len() > 16
            || &name[..pkg.len()] != pkg
            || (pkg.len() < 16 && name[pkg.len()] != 0)
        {
            continue;
        }
        let count = h[8] as usize;
        if count == 0 || count > 4 {
            return None;
        }
        let mut end = 0;
        for i in 0..count {
            let o = 28 + i * 20;
            end = end.max(le(&h[o..]).saturating_add(le(&h[o + 4..])));
        }
        return if end <= AREA { Some(base + AREA) } else { None };
    }
    None
}

struct Scan {
    best: [u32; IDS],
    have: Have,
    free: Option<u32>,
}

fn scan(api: &Api, area: u32) -> Scan {
    let mut s = Scan { best: [0; IDS], have: 0, free: None };
    let mut chunk = [0u8; 64];
    for c in 0..SECTOR / 64 {
        (api.nor_read)(area + c * 64, chunk.as_mut_ptr(), 64);
        for r in 0..8 {
            let rec = &chunk[r * 8..r * 8 + 8];
            if rec[0] == 0xFF {
                s.free = Some(c * 8 + r as u32);
                return s;
            }
            let id = rec[1] as usize;
            if rec[0] == MAGIC && rec[2] == !rec[1] && id < IDS {
                s.best[id] = le(&rec[4..]);
                s.have |= 1 << id;
            }
        }
    }
    s
}

fn write(api: &Api, area: u32, index: u32, id: u8, score: u32) {
    let v = score.to_le_bytes();
    let rec = [MAGIC, id, !id, 0, v[0], v[1], v[2], v[3]];
    (api.nor_write)(area + index * REC, rec.as_ptr(), REC);
}

/// Fills `best` with every saved score; returns a bit mask of the ids found.
pub fn load(api: &Api, pkg: &[u8], best: &mut [u32; IDS]) -> Have {
    match find(api, pkg) {
        Some(area) => {
            let s = scan(api, area);
            *best = s.best;
            s.have
        }
        None => 0,
    }
}

/// The saved score for one game.
pub fn get(api: &Api, pkg: &[u8], id: u8) -> Option<u32> {
    let (pkg, id) = place(pkg, id);
    let mut best = [0; IDS];
    if load(api, pkg, &mut best) & (1 << id) != 0 {
        Some(best[id as usize])
    } else {
        None
    }
}

/// Saves a new best for `id`. The caller decides what counts as better.
pub fn save(api: &Api, pkg: &[u8], id: u8, score: u32) {
    let (pkg, id) = place(pkg, id);
    if id as usize >= IDS {
        return;
    }
    let Some(area) = find(api, pkg) else { return };
    let mut s = scan(api, area);
    if let Some(i) = s.free {
        write(api, area, i, id, score);
        return;
    }
    // Sector full: compact it to one record per game.
    s.best[id as usize] = score;
    s.have |= 1 << id;
    (api.nor_erase_sector)(area);
    let mut i = 0;
    for g in 0..IDS as u8 {
        if s.have & (1 << g) != 0 {
            write(api, area, i, g, s.best[g as usize]);
            i += 1;
        }
    }
}
