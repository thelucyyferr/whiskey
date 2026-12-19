//! Draw-record pool expansion and exhaustion guard for Series 1.0.2.1.
//!
//! The title keeps a 48-byte record for each set of resources a draw names
//! (`gpupool_record48_rebuild_q`), in a pool of 20,000 made once at start.
//! When all are in use, its allocator (`title+0x4f3fad0`) looks once more under
//! a lock, returns null and writes the record there (an access violation writing
//! `+0x10` at `title+0x4f3fc13`).
//!
//! The pool lies behind the frame heaps in a memory region the title reserves
//! and commits whole, and the rest of that region stays unused. Right after the
//! title lays the region out, the pool's size is raised into that rest (up to
//! 40,000 records, matching the title's unchecked 40,000-entry free list). When
//! even that is full, the allocator returns a per-thread scratch buffer and the
//! title's record-for-none index so no null dereference occurs.

use larp_game::hooks::RecordRoom;
use std::cell::UnsafeCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

const RECORDS: usize = 40_000;

struct Room {
    base: usize,
    room: RecordRoom,
    records: usize,
}

static ROOM: OnceLock<Room> = OnceLock::new();

#[repr(align(64))]
struct Scratch {
    cell: UnsafeCell<[u8; 64]>,
}

thread_local! {
    static SCRATCH: Scratch = const { Scratch { cell: UnsafeCell::new([0; 64]) } };
}

static REFUSED: AtomicU64 = AtomicU64::new(0);

extern "system" fn full() -> *mut u8 {
    let n = REFUSED.fetch_add(1, Ordering::Relaxed) + 1;
    if n.is_power_of_two() {
        tracing::warn!(count = n, "record pool: full; affected draws may temporarily lack textures");
    }
    SCRATCH.with(|scratch| scratch.cell.get().cast())
}

fn taken_stub(full: usize, none: usize) -> Vec<u8> {
    let mut stub = vec![0x48, 0x85, 0xFF, 0x75, 0]; // test rdi,rdi; jnz behind
    stub.extend([0x48, 0x83, 0xEC, 0x28, 0x48, 0xB8]); // sub rsp,28h; mov rax, full
    stub.extend((full as u64).to_le_bytes());
    stub.extend([0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x28, 0x48, 0x89, 0xC7, 0x48, 0xB9]); // call rax; add rsp,28h; mov rdi,rax; mov rcx, none
    stub.extend((none as u64).to_le_bytes());
    stub.extend([0x8B, 0x01]); // mov eax,[rcx]
    stub[4] = (stub.len() - 5) as u8;
    stub.extend([0x89, 0x06, 0x48, 0x89, 0xF8, 0xC3]); // mov [rsi],eax; mov rax,rdi; ret
    stub
}

fn asked(value: Option<&str>) -> Option<usize> {
    let Some(text) = value.map(str::trim).filter(|text| !text.is_empty()) else {
        return Some(RECORDS);
    };
    match text.parse() {
        Ok(0) => None,
        Ok(records) => Some(records),
        Err(_) => {
            tracing::warn!("record pool: LARP_RECORD_POOL={text} is not a number; using {RECORDS}");
            Some(RECORDS)
        }
    }
}

fn bytes(room: &RecordRoom, records: usize, pool: (usize, usize), region: (usize, usize)) -> Option<usize> {
    let end = region.0.checked_add(region.1)?;
    if pool.0 < region.0 || pool.1 == 0 || !pool.1.is_multiple_of(room.record) || pool.0.checked_add(pool.1)? > end {
        return None;
    }
    let wanted = records.min(room.most).checked_mul(room.record)?.min(end - pool.0);
    let wanted = wanted - wanted % room.record;
    (wanted > pool.1).then_some(wanted)
}

fn laid_out(_: usize, _: usize) {
    let Some(Room { base, room, records }) = ROOM.get() else {
        return;
    };
    // SAFETY: verified globals of this build's image on the layout thread before pool creation.
    unsafe {
        let long = |at: usize| ((base + at) as *const usize).read_volatile();
        let size = (base + room.bytes) as *mut u32;
        let was = size.read_volatile() as usize;
        match bytes(room, *records, (long(room.records), was), (long(room.region), long(room.region_size))) {
            Some(now) => {
                size.write_volatile(now as u32);
                tracing::info!("record pool: room for {} records, the title's {}", now / room.record, was / room.record);
            }
            None => tracing::info!("record pool: the title's {} records", was / room.record),
        }
    }
}

pub fn install(hash: &str, base: usize) {
    let Some(records) = asked(std::env::var("LARP_RECORD_POOL").ok().as_deref()) else {
        return;
    };
    let Some(room) = larp_game::hooks::hooks(hash).and_then(|h| h.record_room) else {
        return;
    };
    if ROOM.set(Room { base, room, records }).is_err() {
        return;
    }
    // SAFETY: exact verified call site in this image before title execution begins.
    if let Err(e) = unsafe { larp_loader::call_after(base + room.laid_out.rva, &room.laid_out.bytes, laid_out, 0) } {
        tracing::warn!("record pool: the title's size kept ({e})");
    }
    let stub = taken_stub(full as *const () as usize, base + room.none);
    // SAFETY: two whole instructions of this exact image before title execution begins.
    if let Err(e) = unsafe { larp_loader::call_stub(base + room.taken.rva, room.taken.entry, &stub) } {
        tracing::warn!("record pool: its end not caught ({e})");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> RecordRoom {
        larp_game::hooks::hooks("b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93")
            .unwrap()
            .record_room
            .unwrap()
    }

    const REGION: (usize, usize) = (0x4EBD_0000, 49_283_072);
    const POOL: (usize, usize) = (0x50FD_0000, 20_000 * 48);

    #[test]
    fn the_pool_grows_into_the_rest_of_its_region_only() {
        let r = room();
        assert_eq!(bytes(&r, RECORDS, POOL, REGION), Some(40_000 * 48));
        assert_eq!(bytes(&r, 25_000, POOL, REGION), Some(25_000 * 48));
        assert_eq!(bytes(&r, 60_000, POOL, REGION), Some(40_000 * 48));
        assert_eq!(bytes(&r, 20_000, POOL, REGION), None);
    }
}
