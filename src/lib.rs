//! Look up a player's chess rating on USCF, FIDE, Lichess or Chess.com.
//!
//! The crate follows a ports-and-adapters layout. Dependencies point inward:
//!
//! - [`domain`] holds provider-independent types and depends on nothing else here.
//! - [`application`] defines the ports and depends only on `domain`.
//! - [`adapters`] and [`cli`] implement and drive those ports.

pub mod adapters;
pub mod application;
pub mod cli;
pub mod config;
pub mod domain;
