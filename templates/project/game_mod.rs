//! Shared game definitions, simulation systems and client scenes.

pub mod components;
#[cfg(any(feature = "server", feature = "testing"))]
pub mod controllers;
#[cfg(any(feature = "server", feature = "testing"))]
pub mod entities;
pub mod items;
pub mod quests;
#[cfg(feature = "client")]
pub mod scenes;
pub mod skills;
#[cfg(any(feature = "server", feature = "testing"))]
pub mod systems;
#[cfg(any(feature = "server", feature = "testing"))]
pub mod worlds;
