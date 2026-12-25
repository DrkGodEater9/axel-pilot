//! Platform-independent logic of AxelPilot.
//!
//! Nothing here talks to the operating system. The assistant reaches the PC
//! through the traits in [`ports`], so all behaviour can be tested anywhere.

pub mod assistant;
pub mod catalog;
pub mod command;
pub mod gate;
pub mod lesson;
pub mod messages;
pub mod ports;
pub mod text;
