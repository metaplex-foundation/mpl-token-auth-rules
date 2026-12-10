//! The program's data modules, compiled from `programs/token-auth-rules/src` for the integration
//! tests. Only the processor and entrypoint are left out.
#![allow(clippy::all, dead_code, deprecated, non_local_definitions)]

#[path = "../../../src/error.rs"]
pub mod error;
#[path = "../../../src/instruction.rs"]
pub mod instruction;
#[path = "../../../src/payload.rs"]
pub mod payload;
#[path = "../../../src/pda.rs"]
pub mod pda;
#[path = "../../../src/state/mod.rs"]
pub mod state;
#[path = "../../../src/types.rs"]
pub mod types;
/// The program's `utils.rs` with one renamed call (see build.rs).
pub mod utils {
    include!(concat!(env!("OUT_DIR"), "/utils.rs"));
}

pub use solana_program;

solana_program::declare_id!("auth9SigNpDKz4sJJ1DfCTuZrZNSAgh9sFD3rboVmgg");

// The program serializes instructions with borsh 0.10's `try_to_vec`; borsh 1
// spells it `borsh::to_vec` (same encoding).
impl instruction::RuleSetInstruction {
    pub fn try_to_vec(&self) -> borsh::io::Result<Vec<u8>> {
        borsh::to_vec(self)
    }
}

/// What `instruction.rs`'s `AccountContext` derive needs from the processor
/// (not compiled here): the program's `next_optional_account_info`.
pub mod processor {
    use solana_program::{account_info::AccountInfo, program_error::ProgramError};

    pub fn next_optional_account_info<'a, 'b, I: Iterator<Item = &'a AccountInfo<'b>>>(
        iter: &mut I,
    ) -> Result<Option<I::Item>, ProgramError> {
        let account_info = iter.next().ok_or(ProgramError::NotEnoughAccountKeys)?;

        Ok(if account_info.key == &crate::id() {
            None
        } else {
            Some(account_info)
        })
    }
}
