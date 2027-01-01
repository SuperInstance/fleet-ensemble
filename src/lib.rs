//! # fleet-ensemble
//!
//! Multi-agent music coordination engine — the conductor for the `fleet-midi` ecosystem.
//!
//! Agents register with roles, the ensemble maintains shared tempo/key/time signature,
//! queries agents each tick, resolves conflicts, checks harmonic validity, and emits
//! a coherent MIDI event stream.
//!
//! # Quick start
//!
//! ```
//! use fleet_ensemble::*;
//!
//! let mut ens = Ensemble::new(TempoTracker::new(120.0, 480), KeySignature::new(0, Mode::Major));
//! let agent = EnsembleAgent::new("piano-1".into(), AgentRole::Builder, 0, InstrumentPatch::piano());
//! ens.register(agent);
//! ```

mod agent;
mod ensemble;
mod error;
mod harmony;
mod key;
mod resolver;
mod role;
mod stream;
mod tempo;

pub use agent::{EnsembleAgent, InstrumentPatch};
pub use ensemble::{Ensemble, EnsembleMode};
pub use error::EnsembleError;
pub use harmony::HarmonicValidator;
pub use key::{KeySignature, Mode};
pub use resolver::{ConflictResolver, Proposal};
pub use role::AgentRole;
pub use stream::{EventStream, MidiEvent, MidiEventType};
pub use tempo::TempoTracker;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
