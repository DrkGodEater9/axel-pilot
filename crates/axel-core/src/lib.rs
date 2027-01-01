//! Platform-independent logic of AxelPilot.
//!
//! Nothing here talks to the operating system. The assistant reaches the PC
//! through the traits in [`ports`], so all behaviour can be tested anywhere.

pub mod assistant;
pub mod audio;
pub mod brain;
pub mod call;
pub mod catalog;
pub mod command;
pub mod echo;
pub mod gate;
pub mod hearing;
pub mod history;
pub mod lesson;
pub mod messages;
pub mod ports;
pub mod settings;
pub mod text;
