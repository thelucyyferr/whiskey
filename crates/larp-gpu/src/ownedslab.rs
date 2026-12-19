//! Host copies of memory the GPU owns outside the title's alias pool
//! (`crate::shadow`'s owned copies), placed in heaps shared by many.
//!
//! Each such copy was a committed buffer of its own. Making one is a call
//! into the kernel, 1 to 3 ms on an RTX 5060, on the title's render thread
//! that binds the view asking for it. A frame reset made about 210 of them
//! in one frame (190 to 370 ms of the reset's stall), and the world's entry
//! 2,320 (640 ms). Placing a buffer in a heap made already takes
//! microseconds.
//!
//! A copy is placed at the next free offset of the heap made last, and a
//! range is never placed twice: a heap is zeroed when it is made, so a copy
//! starts with zeroed bytes, as a committed buffer did. When a copy does not
//! fit, a new heap is made and the last one is let go here: each placed copy
//! holds its heap (`crate::poolheap::hold`), so a heap goes with the last
//! copy in it, after the card is done with that copy. A copy larger than
//! [`LARGEST`] is committed as before, and so is one whose heap or placement
//! the host refuses.
//!
//! **What heaps keep.** A copy that lives on keeps its whole heap, with the
//! ranges of copies gone before it. So the bytes of the copies alive
//! (`Counts::live`) and of the heaps they keep (`Counts::kept`) are
//! counted, and a heap is made only while the heaps kept, with it, stay
//! within twice the copies alive and [`SLACK`] ([`may_grow`]). Past that a
//! copy is committed on its own until copies are let go. So the heaps
//! kept never pass twice the most bytes of copies alive at once, the slack
//! and the heap being filled; a committed buffer each kept the bytes alive.

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::{AcqRel, Acquire, Relaxed, Release}};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_HEAP_DESC, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS, D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT, ID3D12Heap, ID3D12Resource,
};
use windows::core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl, Interface};

/// The bytes of a heap on `>= 8 GiB` cards.
const HEAP: u64 = 16 << 20;
/// Smaller heap on `<= 6 GiB` cards (`dedicated < 7 GiB`) so pinned copies keep
/// a quarter as much dead slab memory (`4 MiB` producer-segregated slabs).
const TINY_CARD_HEAP: u64 = 4 << 20;
const TINY_CARD: u64 = 7 << 30;
/// The largest copy placed: one heap holds 16 of them on >=8 GiB (4 on <=6 GiB).
const LARGEST: u64 = 1 << 20;
/// A buffer's placement alignment.
const ALIGN: u64 = 1 << 16;
/// What the heaps kept may hold past twice the copies alive.
const SLACK: u64 = 64 << 20;
const TINY_CARD_SLACK: u64 = 16 << 20;

fn heap_size_for(dedicated: u64) -> u64 {
    if dedicated != 0 && dedicated < TINY_CARD {
        TINY_CARD_HEAP
    } else {
        HEAP
    }
}

fn slack_for(heap_bytes: u64) -> u64 {
    if heap_bytes <= TINY_CARD_HEAP {
        TINY_CARD_SLACK
    } else {
        SLACK
    }
}

fn heap_size() -> u64 {
    static SIZE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    if let Some(&size) = SIZE.get() {
        return size;
    }
    let Some(host) = crate::host::host_if_initialized() else { return HEAP };
    *SIZE.get_or_init(|| heap_size_for(host.adapter_memory()))
}

/// The bytes of copies placed and alive, and of the heaps that hold them
/// (with the one placed in now).
#[derive(Default)]
struct Counts {
    live: AtomicU64,
    kept: AtomicU64,
}

static DEFAULT_COUNTS: Counts = Counts {
    live: AtomicU64::new(0),
    kept: AtomicU64::new(0),
};

static UPLOADED_COUNTS: Counts = Counts {
    live: AtomicU64::new(0),
    kept: AtomicU64::new(0),
};

static SHARED_COUNTS: Counts = Counts {
    live: AtomicU64::new(0),
    kept: AtomicU64::new(0),
};

/// A heap's share of `Counts::kept`, given back when the last copy in it
/// and the heap's turn as the one placed in are over.
struct Book {
    counts: &'static Counts,
    heap_bytes: u64,
}

impl Drop for Book {
    fn drop(&mut self) {
        self.counts.kept.fetch_sub(self.heap_bytes, Relaxed);
    }
}

/// A copy's place: kept with the copy, it counts the copy's bytes as alive
/// and its heap as kept until the copy is let go. Reusable slots charge their
/// lifetime to the resource's COM `SlotTag` (`book: None`).
pub(crate) struct Placed {
    book: Option<Arc<Book>>,
    bytes: u64,
}

impl Drop for Placed {
    fn drop(&mut self) {
        if let Some(book) = &self.book {
            book.counts.live.fetch_sub(self.bytes, Relaxed);
        }
    }
}

/// Where in a heap of `heap_bytes` whose next free offset is `next` a buffer of
/// `size` bytes goes (the offset, and the next free one after it); `None` if it
/// does not fit.
fn fit_in(next: u64, size: u64, heap_bytes: u64) -> Option<(u64, u64)> {
    let at = next.checked_next_multiple_of(ALIGN)?;
    let end = at.checked_add(size.checked_next_multiple_of(ALIGN)?)?;
    (end <= heap_bytes).then_some((at, end))
}

#[cfg(test)]
fn fit(next: u64, size: u64) -> Option<(u64, u64)> {
    fit_in(next, size, HEAP)
}

/// Whether one more heap of `heap_bytes` may be made for a copy of `size` bytes,
/// with `live` bytes of copies alive and `kept` bytes of heaps kept.
fn may_grow(live: u64, kept: u64, size: u64, heap_bytes: u64) -> bool {
    kept.saturating_add(heap_bytes)
        <= live
            .saturating_add(size)
            .saturating_mul(2)
            .saturating_add(slack_for(heap_bytes))
}

/// The heap placed in now, and its next free offset.
struct Now<H> {
    heap: H,
    next: u64,
    heap_bytes: u64,
    book: Arc<Book>,
}

/// The heaps copies are placed in, of `H` (a host heap; a stand-in in the
/// tests).
struct Slabs<H> {
    counts: &'static Counts,
    now: Option<Now<H>>,
}

impl<H: Clone> Slabs<H> {
    /// Detaches `self.now` when every copy placed in it has already been
    /// dropped (`Arc::strong_count(&n.book) == 1`), dropping `book` under lock
    /// so `counts.kept` reflects the freed heap before `may_grow` runs while
    /// returning `heap` to be dropped outside the lock (PR #5400).
    fn take_empty_now(&mut self) -> Option<H> {
        let empty = self.now.as_ref().is_some_and(|n| Arc::strong_count(&n.book) == 1);
        if empty {
            let Now { heap, book, .. } = self.now.take().unwrap();
            drop(book);
            Some(heap)
        } else {
            None
        }
    }

    /// Tries to place `bytes` (already aligned to `ALIGN`) in the current heap.
    /// Returns `Ok(Some(...))` on hit, `Ok(None)` when `may_grow` forbids a new
    /// heap (leaving a non-empty `self.now` intact), or `Err(())` when the
    /// caller should create a new heap outside the lock.
    fn try_place_or_need_heap(
        &mut self,
        bytes: u64,
        heap_bytes: u64,
    ) -> (Result<Option<(H, u64, Placed)>, ()>, Option<H>) {
        let counts = self.counts;
        if let Some(n) = self.now.as_mut()
            && let Some((at, end)) = fit_in(n.next, bytes, n.heap_bytes)
        {
            n.next = end;
            counts.live.fetch_add(bytes, Relaxed);
            let placed = Placed {
                book: Some(n.book.clone()),
                bytes,
            };
            return (Ok(Some((n.heap.clone(), at, placed))), None);
        }
        let retired_empty = self.take_empty_now();
        if !may_grow(counts.live.load(Relaxed), counts.kept.load(Relaxed), bytes, heap_bytes) {
            return (Ok(None), retired_empty);
        }
        (Err(()), retired_empty)
    }

    /// Re-checks `self.now` and `may_grow` under lock after an unlocked `make()`,
    /// installing `heap` only if still needed and within the bound.
    fn install_and_place(
        &mut self,
        bytes: u64,
        heap_bytes: u64,
        heap: H,
    ) -> (Option<(H, u64, Placed)>, Option<H>, Option<Now<H>>, Option<H>) {
        let counts = self.counts;
        if let Some(n) = self.now.as_mut()
            && let Some((at, end)) = fit_in(n.next, bytes, n.heap_bytes)
        {
            n.next = end;
            counts.live.fetch_add(bytes, Relaxed);
            let placed = Placed {
                book: Some(n.book.clone()),
                bytes,
            };
            return (Some((n.heap.clone(), at, placed)), Some(heap), None, None);
        }
        let retired_empty = self.take_empty_now();
        if !may_grow(counts.live.load(Relaxed), counts.kept.load(Relaxed), bytes, heap_bytes) {
            return (None, Some(heap), None, retired_empty);
        }
        let Some((at, end)) = fit_in(0, bytes, heap_bytes) else {
            return (None, Some(heap), None, retired_empty);
        };
        let old_now = self.now.take();
        counts.kept.fetch_add(heap_bytes, Relaxed);
        let book = Arc::new(Book { counts, heap_bytes });
        counts.live.fetch_add(bytes, Relaxed);
        let placed = Placed {
            book: Some(book.clone()),
            bytes,
        };
        self.now = Some(Now {
            heap: heap.clone(),
            next: end,
            heap_bytes,
            book,
        });
        (Some((heap, at, placed)), None, old_now, retired_empty)
    }

    /// A heap and an offset in it, never placed before, for a buffer of
    /// `size` bytes, made by `make` if the last does not hold it; `None`
    /// for a copy to commit on its own.
    #[cfg(test)]
    fn place(&mut self, size: u64, make: impl FnOnce() -> Option<H>) -> Option<(H, u64, Placed)> {
        self.place_in(size, HEAP, |_| make())
    }

    #[cfg(test)]
    fn place_in(
        &mut self,
        size: u64,
        heap_bytes: u64,
        make: impl FnOnce(u64) -> Option<H>,
    ) -> Option<(H, u64, Placed)> {
        if size == 0 || size > LARGEST {
            return None;
        }
        let bytes = size.next_multiple_of(ALIGN);
        match self.try_place_or_need_heap(bytes, heap_bytes).0 {
            Ok(hit) => hit,
            Err(()) => {
                let heap = make(heap_bytes)?;
                self.install_and_place(bytes, heap_bytes, heap).0
            }
        }
    }
}

fn place_unlocked<H: Clone>(
    slabs: &Mutex<Slabs<H>>,
    size: u64,
    heap_bytes: u64,
    make: impl FnOnce(u64) -> Option<H>,
) -> Option<(H, u64, Placed)> {
    if size == 0 || size > LARGEST {
        return None;
    }
    let bytes = size.next_multiple_of(ALIGN);
    let (need_heap, retired_empty) = {
        let mut guard = slabs.lock().unwrap_or_else(|e| e.into_inner());
        guard.try_place_or_need_heap(bytes, heap_bytes)
    };
    drop(retired_empty);
    if let Ok(hit) = need_heap {
        return hit;
    }
    // Create the slab heap outside the lock so concurrent placers never
    // stall on WDDM CreateHeap, then re-check both `now` and `may_grow`.
    let heap = make(heap_bytes)?;
    let (res, unused, old_now, retired_empty) = {
        let mut guard = slabs.lock().unwrap_or_else(|e| e.into_inner());
        guard.install_and_place(bytes, heap_bytes, heap)
    };
    drop(unused);
    drop(old_now);
    drop(retired_empty);
    res
}

static DEFAULT_SLABS: Mutex<Slabs<ID3D12Heap>> = Mutex::new(Slabs {
    counts: &DEFAULT_COUNTS,
    now: None,
});

/// Producer-segregated slab pool for CPU-uploaded buffer copies so short-lived
/// uploads never pin long-lived GPU-owned copy heaps.
static UPLOADED_SLABS: Mutex<Slabs<ID3D12Heap>> = Mutex::new(Slabs {
    counts: &UPLOADED_COUNTS,
    now: None,
});

static SHARED_SLABS: Mutex<Slabs<ID3D12Heap>> = Mutex::new(Slabs {
    counts: &SHARED_COUNTS,
    now: None,
});

/// A device-local heap and an offset in it, never placed before, for a GPU-owned
/// copy of `size` bytes, and the place to keep with the copy; `None` for a copy
/// to commit on its own.
pub(crate) fn place(size: u64) -> Option<(ID3D12Heap, u64, Placed)> {
    place_unlocked(&DEFAULT_SLABS, size, heap_size(), make_default)
}

/// A device-local heap and an offset in it for an uploaded buffer copy of
/// `size` bytes, segregated from GPU-owned slabs.
pub(crate) fn place_uploaded(size: u64) -> Option<(ID3D12Heap, u64, Placed)> {
    place_unlocked(&UPLOADED_SLABS, size, heap_size(), make_uploaded)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PoolKind {
    Owned = 0,
    Uploaded = 1,
}

struct ReuseHeap {
    id: u64,
    heap: ID3D12Heap,
    size: u64,
    zeroed_hwm: u64,
    free: BTreeMap<u64, u64>,
    live_bytes: u64,
    free_bytes: u64,
    empty_since: Option<std::time::Instant>,
    _book: Book,
}

impl ReuseHeap {
    fn candidate(&self, bytes: u64, can_zero: bool) -> Option<u64> {
        if self.size - self.zeroed_hwm >= bytes {
            return Some(self.zeroed_hwm);
        }
        if !can_zero {
            return None;
        }
        self.free.iter().find_map(|(&at, &len)| (len >= bytes).then_some(at))
    }

    fn take(&mut self, offset: u64, bytes: u64) -> bool {
        let needs_zero = offset < self.zeroed_hwm;
        if needs_zero {
            let len = self.free.remove(&offset).unwrap();
            if len > bytes {
                self.free.insert(offset + bytes, len - bytes);
            }
        } else {
            self.zeroed_hwm += bytes;
        }
        self.empty_since = None;
        self.live_bytes += bytes;
        self.free_bytes -= bytes;
        needs_zero
    }

    fn give(&mut self, mut offset: u64, bytes: u64) {
        let mut len = bytes;
        if let Some((&at, &prev)) = self.free.range(..offset).next_back()
            && at + prev == offset
        {
            self.free.remove(&at);
            offset = at;
            len += prev;
        }
        if let Some(next) = self.free.remove(&(offset + len)) {
            len += next;
        }
        self.free.insert(offset, len);
        self.live_bytes -= bytes;
        self.free_bytes += bytes;
        if self.live_bytes == 0 {
            self.empty_since = Some(std::time::Instant::now());
        }
    }
}

struct ReuseSlabs {
    pools: Mutex<[Vec<ReuseHeap>; 2]>,
    counts: &'static Counts,
}

static REUSE_COUNTS: Counts = Counts {
    live: AtomicU64::new(0),
    kept: AtomicU64::new(0),
};

static REUSE_SLABS: ReuseSlabs = ReuseSlabs {
    pools: Mutex::new([Vec::new(), Vec::new()]),
    counts: &REUSE_COUNTS,
};

struct Slot {
    slabs: &'static ReuseSlabs,
    pool: PoolKind,
    heap: ID3D12Heap,
    heap_id: u64,
    offset: u64,
    bytes: u64,
    needs_zero: bool,
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut pools = self.slabs.pools.lock().unwrap_or_else(|e| e.into_inner());
        let heaps = &mut pools[self.pool as usize];
        let Some(index) = heaps.iter().position(|h| h.id == self.heap_id) else {
            return;
        };
        heaps[index].give(self.offset, self.bytes);
        self.slabs.counts.live.fetch_sub(self.bytes, Relaxed);
        if heaps[index].live_bytes != 0 {
            return;
        }
        let other = heaps.iter().position(|h| h.id != self.heap_id && h.live_bytes == 0);
        let gone = other.is_some().then(|| heaps.swap_remove(index));
        drop(pools);
        drop(gone);
        if !crate::cardmem::over_target() {
            return;
        }
        let mut pools = self.slabs.pools.lock().unwrap_or_else(|e| e.into_inner());
        let heaps = &mut pools[self.pool as usize];
        let spare = heaps.iter().position(|h| h.live_bytes == 0).map(|i| heaps.swap_remove(i));
        drop(pools);
        drop(spare);
    }
}

const SLOT_TAG_GUID: GUID = GUID::from_u128(0x5a91_6b22_1939_4f86_a8da_561b_e265_cd84);

#[repr(C)]
struct SlotTag {
    methods: &'static IUnknown_Vtbl,
    refs: AtomicU32,
    slot: Slot,
}

impl SlotTag {
    const METHODS: IUnknown_Vtbl = IUnknown_Vtbl {
        QueryInterface: Self::query,
        AddRef: Self::add_ref,
        Release: Self::release,
    };

    fn unknown(slot: Slot) -> IUnknown {
        let tag = Box::new(Self {
            methods: &Self::METHODS,
            refs: AtomicU32::new(1),
            slot,
        });
        // SAFETY: repr(C) with IUnknown_Vtbl first, one owned reference.
        unsafe { IUnknown::from_raw(Box::into_raw(tag).cast()) }
    }

    unsafe extern "system" fn query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
        use windows::Win32::Foundation::{E_NOINTERFACE, E_POINTER, S_OK};
        if out.is_null() {
            return E_POINTER;
        }
        // SAFETY: caller provides live tag and output pointer.
        unsafe {
            if !iid.is_null() && *iid == IUnknown::IID {
                Self::add_ref(this);
                *out = this;
                return S_OK;
            }
            *out = std::ptr::null_mut();
        }
        E_NOINTERFACE
    }

    unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
        // SAFETY: live SlotTag.
        unsafe { &*this.cast::<Self>() }.refs.fetch_add(1, Relaxed) + 1
    }

    unsafe extern "system" fn release(this: *mut c_void) -> u32 {
        // SAFETY: consumes one reference; last ref retires slot behind GPU fence.
        let left = unsafe { &*this.cast::<Self>() }.refs.fetch_sub(1, AcqRel) - 1;
        if left == 0 {
            let tag = unsafe { Box::from_raw(this.cast::<Self>()) };
            crate::host::retire(tag.slot);
        }
        left
    }
}

static ZERO_SOURCE: OnceLock<Option<ID3D12Resource>> = OnceLock::new();
static PENDING_ZEROS: Mutex<Vec<(ID3D12Resource, u64)>> = Mutex::new(Vec::new());
static ZEROS_WAITING: AtomicBool = AtomicBool::new(false);

pub(crate) fn zero_source() -> Option<&'static ID3D12Resource> {
    ZERO_SOURCE
        .get_or_init(|| crate::host::host()?.uav_buffer(crate::hostmem::Pool::Copies, LARGEST))
        .as_ref()
}

pub(crate) fn zeros_waiting() -> bool {
    ZEROS_WAITING.load(Acquire)
}

pub(crate) fn take_pending_zeros() -> Vec<(ID3D12Resource, u64)> {
    let mut queue = PENDING_ZEROS.lock().unwrap_or_else(|e| e.into_inner());
    ZEROS_WAITING.store(false, Release);
    std::mem::take(&mut *queue)
}

fn reuse_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = match std::env::var("LARP_COPY_SLAB_REUSE").ok().as_deref().map(str::trim) {
            Some("0" | "off" | "false" | "no" | "OFF" | "FALSE" | "NO") => false,
            _ => true,
        };
        tracing::info!(on, "host copies: slot-reusing copy slabs (LARP_COPY_SLAB_REUSE)");
        on
    })
}

fn reuse_capacity() -> u64 {
    if heap_size() <= TINY_CARD_HEAP {
        TINY_CARD_HEAP
    } else {
        8 << 20
    }
}

impl ReuseSlabs {
    fn allocate(&'static self, pool: PoolKind, size: u64) -> Option<Slot> {
        if size == 0 || size > LARGEST {
            return None;
        }
        let bytes = size.next_multiple_of(ALIGN);
        let can_zero = !matches!(ZERO_SOURCE.get(), Some(None));
        let counts = self.counts;
        let place = |heaps: &mut Vec<ReuseHeap>| {
            let (h, offset) = heaps
                .iter_mut()
                .filter(|h| h.free_bytes >= bytes)
                .filter_map(|h| h.candidate(bytes, can_zero).map(|at| (h, at)))
                .min_by_key(|(h, _)| h.free_bytes)?;
            let needs_zero = h.take(offset, bytes);
            counts.live.fetch_add(bytes, Relaxed);
            Some(Slot {
                slabs: self,
                pool,
                heap: h.heap.clone(),
                heap_id: h.id,
                offset,
                bytes,
                needs_zero,
            })
        };
        {
            let mut pools = self.pools.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(hit) = place(&mut pools[pool as usize]) {
                return Some(hit);
            }
            let cap = reuse_capacity();
            if !may_grow(counts.live.load(Relaxed), counts.kept.load(Relaxed), bytes, cap) {
                return None;
            }
        }
        let cap = reuse_capacity();
        let heap = match pool {
            PoolKind::Owned => make_default(cap)?,
            PoolKind::Uploaded => make_uploaded(cap)?,
        };
        let mut pools = self.pools.lock().unwrap_or_else(|e| e.into_inner());
        let heaps = &mut pools[pool as usize];
        if let Some(hit) = place(heaps) {
            drop(pools);
            drop(heap);
            return Some(hit);
        }
        counts.kept.fetch_add(cap, Relaxed);
        heaps.push(ReuseHeap {
            id: crate::host::fresh_id(),
            heap,
            size: cap,
            zeroed_hwm: 0,
            free: BTreeMap::new(),
            live_bytes: 0,
            free_bytes: cap,
            empty_since: None,
            _book: Book { counts, heap_bytes: cap },
        });
        place(heaps)
    }

    fn sweep(&self) {
        let over = crate::cardmem::over_target();
        let max_idle = std::time::Duration::from_secs(if over { 1 } else { 5 });
        let mut gone = Vec::new();
        let Ok(mut pools) = self.pools.try_lock() else {
            return;
        };
        for pool in pools.iter_mut() {
            let mut i = 0;
            while i < pool.len() {
                if pool[i].empty_since.is_some_and(|t| over || t.elapsed() >= max_idle) {
                    gone.push(pool.swap_remove(i));
                } else {
                    i += 1;
                }
            }
        }
        drop(pools);
        drop(gone);
    }
}

fn reuse_buffer(size: u64, pool: PoolKind) -> Option<(ID3D12Resource, Placed)> {
    let host = crate::host::host()?;
    let slot = REUSE_SLABS.allocate(pool, size)?;
    let needs_zero = slot.needs_zero;
    if needs_zero {
        zero_source()?;
    }
    let buffer = match pool {
        PoolKind::Owned => host.owned_title_buffer(size, Some((&slot.heap, slot.offset)))?,
        PoolKind::Uploaded => host.uav_buffer_from(&slot.heap, slot.offset, size)?,
    };
    let unknown = SlotTag::unknown(slot);
    // SAFETY: resource retains SlotTag through its final COM release.
    if let Err(error) = unsafe { buffer.SetPrivateDataInterface(&SLOT_TAG_GUID, &unknown) } {
        std::mem::forget(unknown);
        tracing::warn!(%error, "copy slab tag refused, retiring slot permanently");
        return None;
    }
    if needs_zero {
        let mut queue = PENDING_ZEROS.lock().unwrap_or_else(|e| e.into_inner());
        queue.push((buffer.clone(), size));
        ZEROS_WAITING.store(true, Release);
    }
    crate::host::note_buffer("unordered access", &buffer, size);
    Some((buffer, Placed { book: None, bytes: 0 }))
}

/// Allocates a device-local GPU-owned buffer copy from the slot-reusing copy
/// slab pool (or falls back to bump slabs if `LARP_COPY_SLAB_REUSE=0`).
pub(crate) fn owned_buffer(size: u64) -> Option<(ID3D12Resource, Placed)> {
    if size == 0 || size > LARGEST {
        return None;
    }
    if reuse_enabled() {
        return reuse_buffer(size, PoolKind::Owned);
    }
    let (heap, offset, placed) = place(size)?;
    let buffer = crate::host::host()?.owned_title_buffer(size, Some((&heap, offset)))?;
    crate::poolheap::hold(&buffer, &heap).then_some((buffer, placed))
}

/// Allocates a device-local uploaded buffer copy from the slot-reusing copy
/// slab pool (or falls back to bump slabs if `LARP_COPY_SLAB_REUSE=0`).
pub(crate) fn uploaded_buffer(size: u64) -> Option<(ID3D12Resource, Placed)> {
    if size == 0 || size > LARGEST {
        return None;
    }
    if reuse_enabled() {
        return reuse_buffer(size, PoolKind::Uploaded);
    }
    let (heap, offset, placed) = place_uploaded(size)?;
    let buffer = crate::host::host()?.uav_buffer_from(&heap, offset, size)?;
    if !crate::poolheap::hold(&buffer, &heap) {
        return None;
    }
    crate::host::note_buffer("unordered access", &buffer, size);
    Some((buffer, placed))
}

/// Releases any active slab heap whose placed copies have all been dropped.
pub(crate) fn sweep_empty() {
    REUSE_SLABS.sweep();
    for slabs in [&DEFAULT_SLABS, &UPLOADED_SLABS, &SHARED_SLABS] {
        let retired = slabs
            .try_lock()
            .ok()
            .and_then(|mut g| g.take_empty_now());
        drop(retired);
    }
}

/// A CPU-visible `WRITE_BACK` L0 heap and offset in it, never placed before,
/// for a mirrored buffer of `size` bytes; `None` to commit on its own (PR #5400).
pub(crate) fn place_shared(size: u64) -> Option<(ID3D12Heap, u64, Placed)> {
    place_unlocked(&SHARED_SLABS, size, heap_size(), make_shared)
}

static DEFAULT_SAID: std::sync::Once = std::sync::Once::new();
static UPLOADED_SAID: std::sync::Once = std::sync::Once::new();
static SHARED_SAID: std::sync::Once = std::sync::Once::new();

fn make_default(heap_bytes: u64) -> Option<ID3D12Heap> {
    make_heap(
        heap_bytes,
        D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        },
        crate::residency::Priority::Critical,
        &DEFAULT_COUNTS,
        &DEFAULT_SAID,
        "host copies of memory the GPU owns",
    )
}

fn make_uploaded(heap_bytes: u64) -> Option<ID3D12Heap> {
    make_heap(
        heap_bytes,
        D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        },
        crate::residency::Priority::Critical,
        &UPLOADED_COUNTS,
        &UPLOADED_SAID,
        "host copies of uploaded buffers",
    )
}

fn make_shared(heap_bytes: u64) -> Option<ID3D12Heap> {
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_CPU_PAGE_PROPERTY_WRITE_BACK, D3D12_HEAP_TYPE_CUSTOM, D3D12_MEMORY_POOL_L0,
    };
    make_heap(
        heap_bytes,
        D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_CUSTOM,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
            MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
            ..Default::default()
        },
        crate::residency::Priority::Low,
        &SHARED_COUNTS,
        &SHARED_SAID,
        "host copies of mirrored buffers (shared)",
    )
}

fn make_heap(
    heap_bytes: u64,
    properties: D3D12_HEAP_PROPERTIES,
    priority: crate::residency::Priority,
    counts: &Counts,
    said: &'static std::sync::Once,
    label: &'static str,
) -> Option<ID3D12Heap> {
    let host = crate::host::host()?;
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: heap_bytes,
        Properties: properties,
        Alignment: 0,
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
    };
    let mut heap: Option<ID3D12Heap> = None;
    // SAFETY: plain creation.
    let made = unsafe { host.device.CreateHeap(&desc, &mut heap) };
    let Some(heap) = made.as_ref().ok().and(heap) else {
        said.call_once(|| {
            tracing::warn!(error = ?made.err(), "host copies: no heap to place them in ({label}): each is made on its own (said once)")
        });
        return None;
    };
    crate::hostmem::heap(crate::hostmem::Pool::Copies, &heap);
    crate::residency::set_heap(&host.device, &heap, priority);
    crate::host::name(&heap, || label.to_owned());
    tracing::debug!(
        heap_mb = heap_bytes >> 20,
        live_mb = counts.live.load(Relaxed) >> 20,
        kept_mb = (counts.kept.load(Relaxed) + heap_bytes) >> 20,
        "host copies: a heap made ({label})"
    );
    Some(heap)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts() -> &'static Counts {
        Box::leak(Box::default())
    }

    #[test]
    fn copies_are_placed_one_after_another_on_64_kib() {
        assert_eq!(fit(0, 1), Some((0, ALIGN)));
        assert_eq!(fit(ALIGN, 3 * ALIGN), Some((ALIGN, 4 * ALIGN)));
        assert_eq!(fit(ALIGN + 1, ALIGN), Some((2 * ALIGN, 3 * ALIGN)));
    }

    #[test]
    fn a_copy_that_does_not_fit_asks_for_a_new_heap() {
        assert_eq!(fit(HEAP - ALIGN, ALIGN), Some((HEAP - ALIGN, HEAP)));
        assert_eq!(fit(HEAP - ALIGN, ALIGN + 1), None);
        assert_eq!(fit(HEAP, 1), None);
        assert_eq!(fit(u64::MAX - 1, ALIGN), None);
    }

    #[test]
    fn the_largest_copy_fits_a_fresh_heap_many_times() {
        const { assert!(LARGEST <= HEAP / 16) };
        assert_eq!(fit(0, LARGEST), Some((0, LARGEST)));
    }

    #[test]
    fn copies_and_heaps_are_counted_until_let_go() {
        let c = counts();
        let mut slabs = Slabs::<u32> {
            counts: c,
            now: None,
        };
        let a = slabs.place(1, || Some(1)).unwrap();
        let b = slabs.place(ALIGN + 1, || unreachable!()).unwrap();
        assert_eq!((a.0, a.1, b.0, b.1), (1, 0, 1, ALIGN));
        assert_eq!(
            (c.live.load(Relaxed), c.kept.load(Relaxed)),
            (3 * ALIGN, HEAP)
        );
        assert!(slabs.place(LARGEST + 1, || unreachable!()).is_none());
        drop((a, b));
        assert_eq!(c.live.load(Relaxed), 0);
        // The heap placed in now is still kept.
        assert_eq!(c.kept.load(Relaxed), HEAP);
        slabs.now = None;
        assert_eq!(c.kept.load(Relaxed), 0);
    }

    /// Places 200,000 copies of 64 KiB, the `n`th let go `life(n)` copies
    /// later (never for `None`), and checks after each that the heaps kept
    /// stay within twice the most copies alive so far, the slack and the
    /// heap being filled. Returns the copies placed, those left to commit,
    /// and the bytes of copies alive and of heaps kept at the end.
    fn churn(life: impl Fn(u32) -> Option<u32>) -> (u32, u32, u64, u64) {
        let c = counts();
        let mut slabs = Slabs::<u32> {
            counts: c,
            now: None,
        };
        let mut alive: std::collections::BTreeMap<u32, Vec<Placed>> = Default::default();
        let mut forever = Vec::new();
        let (mut placed, mut committed, mut most) = (0, 0, 0);
        for n in 0..200_000u32 {
            alive.remove(&n);
            match slabs.place(ALIGN, || Some(n)) {
                Some((_, _, p)) => {
                    placed += 1;
                    match life(n) {
                        Some(l) => alive.entry(n + l.max(1)).or_default().push(p),
                        None => forever.push(p),
                    }
                }
                None => committed += 1,
            }
            let (live, kept) = (c.live.load(Relaxed), c.kept.load(Relaxed));
            most = most.max(live);
            assert!(
                kept <= 2 * most + SLACK + HEAP,
                "kept {kept} most alive {most} at {n}"
            );
        }
        (
            placed,
            committed,
            c.live.load(Relaxed),
            c.kept.load(Relaxed),
        )
    }

    /// Copies let go after a few hundred others, as a frame's are: all are
    /// placed.
    #[test]
    fn short_lived_copies_are_all_placed() {
        let (placed, committed, _, kept) = churn(|n| Some(200 + n % 300));
        assert_eq!((placed, committed), (200_000, 0));
        // The copies of about two heaps alive at the end.
        assert!(kept <= 3 * HEAP, "kept {kept}");
    }

    /// Lifetimes from one copy to about 100,000, spread: the heaps kept stay
    /// within the bound, and every copy is placed or committed.
    #[test]
    fn staggered_lifetimes_stay_within_the_bound() {
        let (placed, committed, _, _) = churn(|n| Some(n.wrapping_mul(2_654_435_761) % 100_000));
        assert_eq!(placed + committed, 200_000);
    }

    /// One copy in seven kept for good pins every heap: past the bound the
    /// rest are committed on their own, and the heaps kept stay within it.
    #[test]
    fn copies_kept_for_good_fall_back_to_their_own_buffers() {
        let (placed, committed, _, _) = churn(|n| (n % 7 != 0).then_some(300));
        assert!(
            placed > 0 && committed > 0,
            "placed {placed} committed {committed}"
        );
    }

    #[test]
    fn tiny_cards_use_4_mib_owned_slab_heaps() {
        assert_eq!(heap_size_for(6 << 30), TINY_CARD_HEAP);
        assert_eq!(TINY_CARD_HEAP, 4 << 20);
        assert_eq!(heap_size_for(8 << 30), HEAP);
        assert_eq!(heap_size_for(0), HEAP);
        let c = counts();
        let mut slabs = Slabs::<u32> { counts: c, now: None };
        let mut holds = Vec::new();
        for i in 0..5u32 {
            holds.push(slabs.place_in(LARGEST, TINY_CARD_HEAP, |bytes| {
                assert_eq!(bytes, TINY_CARD_HEAP);
                Some(i)
            }).unwrap());
        }
        // 4 slabs fit in the first 4 MiB heap; 5th opens a second 4 MiB heap.
        assert_eq!(holds[3].0, 0);
        assert_eq!(holds[4].0, 4);
        assert_eq!(c.kept.load(Relaxed), 2 * TINY_CARD_HEAP);
        drop(holds);
        slabs.now = None;
        assert_eq!(c.kept.load(Relaxed), 0);
    }

    #[test]
    fn concurrent_unlocked_create_reuses_winning_heap_and_keeps_now_when_capped() {
        let c = counts();
        let slabs = Mutex::new(Slabs::<u32> {
            counts: c,
            now: None,
        });

        let mut g = slabs.lock().unwrap();
        assert!(g.try_place_or_need_heap(ALIGN, HEAP).0.is_err());
        drop(g);

        let mut g = slabs.lock().unwrap();
        let (first, unused1, _, _) = g.install_and_place(ALIGN, HEAP, 101u32);
        let first = first.unwrap();
        assert_eq!((first.0, first.1), (101, 0));
        assert!(unused1.is_none());

        let (second, unused2, _, _) = g.install_and_place(ALIGN, HEAP, 202u32);
        let second = second.unwrap();
        assert_eq!((second.0, second.1), (101, ALIGN));
        assert_eq!(unused2, Some(202));
        assert_eq!(c.kept.load(Relaxed), HEAP);

        let book3 = Arc::new(Book { counts: c, heap_bytes: HEAP });
        let _live_pin = book3.clone();
        let mut g2_slabs = Slabs::<u32> {
            counts: c,
            now: Some(Now {
                heap: 303,
                next: HEAP,
                heap_bytes: HEAP,
                book: book3,
            }),
        };
        c.kept.store(2 * c.live.load(Relaxed) + SLACK, Relaxed);
        assert!(matches!(g2_slabs.try_place_or_need_heap(ALIGN, HEAP), (Ok(None), None)));
        assert_eq!(g2_slabs.now.as_ref().unwrap().heap, 303);

        let (capped, unused3, old3, empty3) = g2_slabs.install_and_place(ALIGN, HEAP, 404);
        assert!(capped.is_none());
        assert_eq!(unused3, Some(404));
        assert!(old3.is_none());
        assert!(empty3.is_none());
        assert_eq!(g2_slabs.now.as_ref().unwrap().heap, 303);
    }

    #[test]
    fn default_and_shared_pools_keep_independent_counts() {
        let default_before = (
            DEFAULT_COUNTS.live.load(Relaxed),
            DEFAULT_COUNTS.kept.load(Relaxed),
        );
        let shared_before = (
            SHARED_COUNTS.live.load(Relaxed),
            SHARED_COUNTS.kept.load(Relaxed),
        );
        let shared_slabs = Mutex::new(Slabs::<u32> {
            counts: &SHARED_COUNTS,
            now: None,
        });
        let got = place_unlocked(&shared_slabs, ALIGN, HEAP, |_| Some(77)).unwrap();
        assert_eq!(got.0, 77);
        assert_eq!(
            (
                DEFAULT_COUNTS.live.load(Relaxed),
                DEFAULT_COUNTS.kept.load(Relaxed),
            ),
            default_before
        );
        assert_eq!(SHARED_COUNTS.live.load(Relaxed), shared_before.0 + ALIGN);
        assert_eq!(SHARED_COUNTS.kept.load(Relaxed), shared_before.1 + HEAP);
        drop(got);
        drop(shared_slabs);
        assert_eq!(SHARED_COUNTS.live.load(Relaxed), shared_before.0);
        assert_eq!(SHARED_COUNTS.kept.load(Relaxed), shared_before.1);
    }
}
