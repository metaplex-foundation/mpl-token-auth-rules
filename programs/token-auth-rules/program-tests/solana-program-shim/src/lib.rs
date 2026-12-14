//! Test-only facade over `solana-program` 4.x that also provides the few
//! `solana-program` 1.x items the program sources still name.
//!
//! The integration tests compile the program's data modules (state, payload,
//! instruction builders, PDAs, errors) from `../src` against this crate, so
//! the bytes they send on-chain come from the same code as the program, while
//! the test harness (solana-program-test 4.x) can load SBPF v3 builds.

pub use solana_program::*;

/// `solana_program::decode_error` (removed after 2.x).
pub mod decode_error {
    /// The part of the 1.x trait the program implements.
    pub trait DecodeError<E> {
        fn type_of() -> &'static str;
    }
}

/// `solana_program::program_error` plus the 1.x `PrintProgramError` trait.
pub mod program_error {
    pub use solana_program::program_error::*;

    /// Same shape as the 1.x trait (the bounds are not needed off-chain).
    pub trait PrintProgramError {
        fn print<E>(&self);
    }
}

/// `solana_program::program_memory` with the 1.x safe `sol_memcmp` signature.
pub mod program_memory {
    /// Safe wrapper with the 1.x signature.
    pub fn sol_memcmp(s1: &[u8], s2: &[u8], n: usize) -> i32 {
        // SAFETY: the 1.x function had the same contract; callers pass slices
        // of at least `n` bytes.
        unsafe { solana_program::program_memory::sol_memcmp(s1, s2, n) }
    }
}

/// `solana_program::system_instruction` (moved to solana-system-interface).
pub use solana_system_interface::instruction as system_instruction;

/// `solana_program::system_program` (moved to solana-system-interface).
pub mod system_program {
    pub use solana_system_interface::program::{check_id, id, ID};
}

/// `solana_program::keccak` with the 1.x `Hash` (public `.0` field).
pub mod keccak {
    pub use solana_program::keccak::*;

    /// 1.x keccak `Hash`: a public 32-byte tuple struct.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Hash(pub [u8; 32]);

    /// Same as the 1.x `keccak::hashv`.
    pub fn hashv(vals: &[&[u8]]) -> Hash {
        Hash(solana_program::keccak::hashv(vals).to_bytes())
    }
}
