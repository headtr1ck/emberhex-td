//! The whole game, played without a window or a graphics card.
//!
//! Each test is meant to have a process of its own (`cargo nextest run`): the engine keeps some things
//! once for a process, and so does the place of the save file.

mod game;
mod menus;
