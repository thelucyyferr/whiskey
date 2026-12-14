//! SIMD-accelerated BCPack texture decoding via `fast-bcpack` 0.2.0.
//! Preserves exact DirectStorage cache parity (`IDENTITY`) with the legacy decoder.

pub use fast_bcpack::{Error, TABLES_SIZE};
use fast_bcpack::{bc6h, bc7, format::Mode, rans};

/// The tables larp ships with (see [`Tables::parse`]).
const BUILTIN: &[u8] = include_bytes!("bcpack-tables.bin");

/// Preserve the exact legacy decoder + table byte identity hashed by the
/// DirectStorage decoded-texture store so existing caches stay 100% valid.
pub const IDENTITY: [&[u8]; 4] = [
    include_bytes!("bcpack/legacy.rs"),
    include_bytes!("bcpack/avx2.rs"),
    include_bytes!("bcpack/bc7_fast.rs"),
    BUILTIN,
];

/// Retain the dictionary A/B switch and its separate storage identity.
pub fn old_bc7_reading() -> bool {
    std::env::var_os("LARP_BCPACK_OLD_BC7").is_some_and(|v| v == "1")
}

pub struct Tables(fast_bcpack::Tables);

impl Tables {
    pub fn builtin() -> Result<Self, Error> {
        Self::parse(BUILTIN)
    }

    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        Self::parse_with(bytes, old_bc7_reading())
    }

    pub fn parse_with(bytes: &[u8], old_bc7: bool) -> Result<Self, Error> {
        if !old_bc7 || bytes.len() != TABLES_SIZE {
            return fast_bcpack::Tables::parse(bytes).map(Self);
        }
        const INDICES: usize = 50 + 2;
        const ENTRY: usize = INDICES + 32 * 2;
        let mut bytes = bytes.to_vec();
        for entry in bytes[TABLES_SIZE - 255 * ENTRY..].chunks_exact_mut(ENTRY) {
            entry.copy_within(INDICES + 2.., INDICES);
            entry[ENTRY - 2..].fill(0);
        }
        fast_bcpack::Tables::parse(&bytes).map(Self)
    }
}

/// Decode as many blocks as fit in `dst`, ignoring trailing source bytes.
pub fn decode(bc: u8, src: &[u8], dst: &mut [u8], tables: &Tables) -> Result<(), Error> {
    match fast_bcpack::decode(bc, src, dst, &tables.0) {
        Err(error) if matches!(bc, 6 | 7) && !dst.is_empty() && dst.len().is_multiple_of(16) => {
            decode_controls(bc, src, dst, &tables.0, error)
        }
        result => result,
    }
}

/// Cold fallback preserving prefix writes on undefined BC6H/BC7 control codes.
#[cold]
fn decode_controls(
    bc: u8,
    src: &[u8],
    dst: &mut [u8],
    tables: &fast_bcpack::Tables,
    error: Error,
) -> Result<(), Error> {
    let mode = if bc == 6 { Mode::Bc6h } else { Mode::Bc7 };
    let Ok(mut lanes) = rans::decode_slice(src, mode.alphabet_bits(), dst.len() / 8) else {
        return Err(error);
    };
    let invalid = lanes.lane(15).chunks_exact(2).position(|pair| {
        if bc == 6 {
            pair[0] >= 14
        } else {
            tables.bc7.control[bc7::control_code(pair[0], pair[1])].is_none()
        }
    });
    if let Some(block) = invalid {
        if block == 0 {
            return Err(error);
        }
        let keep = block * 2;
        for lane in 1..lanes.lanes {
            let start = lane * lanes.target;
            lanes.symbols.copy_within(start..start + keep, lane * keep);
        }
        lanes.target = keep;
        lanes.symbols.truncate(lanes.lanes * keep);
    }
    let blocks = if bc == 6 {
        bc6h::assemble(&lanes, &tables.bc6h)?.blocks
    } else {
        bc7::assemble(&lanes, &tables.bc7).blocks
    };
    dst[..blocks.len()].copy_from_slice(&blocks);
    if invalid.is_some() {
        Err(error)
    } else {
        Ok(())
    }
}
