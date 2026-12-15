#![allow(dead_code, unused_imports)] // Keeps our cfg's from becoming too convoluted in here

trait Rng {
    fn u128() -> u128;
    fn u64() -> u64;
    fn u16() -> u16;
}

pub(crate) fn u128() -> u128 {
    imp::RngImp::u128()
}

pub(crate) fn u64() -> u64 {
    imp::RngImp::u64()
}

pub(crate) fn u16() -> u16 {
    imp::RngImp::u16()
}

mod imp {
    use super::*;

    #[cfg(all(
        target_family = "wasm",
        any(target_os = "unknown", target_os = "none"),
        any(feature = "js", feature = "rng-getrandom")
    ))]
    use uuid_rng_internal_lib::__private::getrandom;

    #[cfg(all(
        target_family = "wasm",
        any(target_os = "unknown", target_os = "none"),
        feature = "rng-rand"
    ))]
    use uuid_rng_internal_lib::__private::rand;

    // Using `getrandom`
    #[cfg(all(
        not(all(feature = "rng-rand", not(feature = "rng-getrandom"))),
        any(
            not(all(target_family = "wasm", any(target_os = "unknown", target_os = "none"))),
            feature = "js",
            feature = "rng-getrandom"
        )
    ))]
    pub(super) struct RngImp;

    #[cfg(all(
        not(all(feature = "rng-rand", not(feature = "rng-getrandom"))),
        any(
            not(all(target_family = "wasm", any(target_os = "unknown", target_os = "none"))),
            feature = "js",
            feature = "rng-getrandom"
        )
    ))]
    impl Rng for RngImp {
        fn u128() -> u128 {
            let mut bytes = [0u8; 16];

            getrandom::fill(&mut bytes).unwrap_or_else(|err| {
                // NB: getrandom::Error has no source; this is adequate display
                panic!("could not retrieve random bytes for uuid: {}", err)
            });

            u128::from_ne_bytes(bytes)
        }

        fn u64() -> u64 {
            let mut bytes = [0u8; 8];

            getrandom::fill(&mut bytes).unwrap_or_else(|err| {
                // NB: getrandom::Error has no source; this is adequate display
                panic!("could not retrieve random bytes for uuid: {}", err)
            });

            u64::from_ne_bytes(bytes)
        }

        fn u16() -> u16 {
            let mut bytes = [0u8; 2];

            getrandom::fill(&mut bytes).unwrap_or_else(|err| {
                // NB: getrandom::Error has no source; this is adequate display
                panic!("could not retrieve random bytes for uuid: {}", err)
            });

            u16::from_ne_bytes(bytes)
        }
    }

    // Using `rand`
    #[cfg(all(feature = "rng-rand", not(feature = "rng-getrandom")))]
    pub(super) struct RngImp;

    #[cfg(all(feature = "rng-rand", not(feature = "rng-getrandom")))]
    impl Rng for RngImp {
        fn u128() -> u128 {
            rand::random()
        }

        fn u64() -> u64 {
            rand::random()
        }

        fn u16() -> u16 {
            rand::random()
        }
    }

    // Unsupported
    #[cfg(all(
        target_family = "wasm",
        any(target_os = "unknown", target_os = "none"),
        not(feature = "js"),
        not(feature = "rng-getrandom"),
        not(feature = "rng-rand")
    ))]
    compile_error!("to use `uuid` on `wasm32-unknown-unknown`, specify a source of randomness using one of the `js`, `rng-getrandom`, or `rng-rand` features");

    #[cfg(all(
        target_family = "wasm",
        any(target_os = "unknown", target_os = "none"),
        not(feature = "js"),
        not(feature = "rng-getrandom"),
        not(feature = "rng-rand")
    ))]
    pub(super) struct RngImp;

    #[cfg(all(
        target_family = "wasm",
        any(target_os = "unknown", target_os = "none"),
        not(feature = "js"),
        not(feature = "rng-getrandom"),
        not(feature = "rng-rand")
    ))]
    impl Rng for RngImp {
        fn u128() -> u128 {
            unreachable!()
        }

        fn u64() -> u64 {
            unreachable!()
        }

        fn u16() -> u16 {
            unreachable!()
        }
    }
}
