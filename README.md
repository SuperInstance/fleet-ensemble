# fleet-ensemble

[![crates.io](https://img.shields.io/crates/v/fleet-ensemble.svg)](https://crates.io/crates/fleet-ensemble)
[![docs.rs](https://docs.rs/fleet-ensemble/badge.svg)](https://docs.rs/fleet-ensemble)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## The Problem

Multiple agents collaborating on music need coordination. But not all collaboration is the same:

- An orchestra needs a **conductor** — synchronous, everyone follows the same clock
- A jazz combo needs **cues** — asynchronous, agents signal each other
- An AI fleet needs **improvisation** — agents react to what they hear, no central control

Most multi-agent music systems pick one model. Real musical collaboration mixes all three. `fleet-ensemble` takes note proposals from several agents and turns them into one MIDI event stream, in one of three modes. It does not make sound and the agents are yours: each tick you hand it what they propose.

## The Three Modes

- **Synchronous** (orchestra): every tick, proposals are resolved and emitted at once.
- **Asynchronous** (chamber music): proposals are held and released together on the next weak beat. `finalize` writes out anything still held.
- **Improvisational** (free jazz): proposals pass through without conflict resolution.

The harmonic validator applies to note-ons in all three.

```rust
use fleet_ensemble::*;

let mut ensemble = Ensemble::new(TempoTracker::new(120.0, 480), KeySignature::c_major());
ensemble.register(EnsembleAgent::new(
    "bass".into(),
    AgentRole::Builder,
    0,
    InstrumentPatch::bass(),
));

let events = ensemble.tick(vec![Proposal {
    role: AgentRole::Builder,
    agent_id: "bass".into(),
    event: MidiEvent::note_on(0, 0, 36, 100),
}]);
assert_eq!(events.len(), 1);
```

## Roles and Conflicts

`AgentRole` sets priority, `Conductor` first. When two agents start the same pitch on one channel, one note-on is kept. `ConflictResolver::winner_takes_all()` keeps one non-note-off event per channel per tick. Note-offs always pass, also from muted agents.

## What is checked

The validator checks note range and, if asked, the key. It does not check voice leading; `HarmonicValidator::check_parallel` is there for comparing two consecutive pairs of notes yourself.

## Links

- [Documentation](https://docs.rs/fleet-ensemble)
- [Repository](https://github.com/SuperInstance/fleet-ensemble)
- [crates.io](https://crates.io/crates/fleet-ensemble)

## License

MIT
