//! Implementation details for the `uuid` crate.
//!
//! This crate is not meant to be used directly. Its only purpose is to show a `uuid`-specific compilation error
//! on `wasm` targets when no source of randomness is configured.

#![no_std]

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "getrandom")]
    pub use getrandom;

    #[cfg(feature = "rand")]
    pub use rand;
}
