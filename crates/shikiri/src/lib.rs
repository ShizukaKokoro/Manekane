//! しきり
//!
//! 数直線を範囲で区切り、二分探索で当てはまる範囲を探すライブラリ。
#![warn(
    missing_docs,
    rustdoc::missing_crate_level_docs,
    unused_results,
    clippy::complexity,
    clippy::perf,
    clippy::style
)]
#![deny(clippy::correctness, clippy::suspicious)]

pub mod multi_block;
pub mod multi_range;
