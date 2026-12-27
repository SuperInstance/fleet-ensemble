use fleet_ensemble::*;

fn p(role: AgentRole, id: &str, event: MidiEvent) -> Proposal {
    Proposal {
        role,
        agent_id: id.into(),
        event,
    }
}

fn band(tpb: u32) -> Ensemble {
    let mut e = Ensemble::new(TempoTracker::new(120.0, tpb), KeySignature::c_major());
    e.register(EnsembleAgent::new(
        "a".into(),
        AgentRole::Builder,
        0,
        InstrumentPatch::piano(),
    ));
    e
}

#[test]
fn asynchronous_mode_keeps_what_it_holds() {
    let mut e = band(4);
    e.set_mode(EnsembleMode::Asynchronous);
    let mut out = Vec::new();
    for t in 0..8 {
        let event = if t % 2 == 0 {
            MidiEvent::note_on(0, 0, 60, 90)
        } else {
            MidiEvent::note_off(0, 0, 60, 0)
        };
        out.extend(e.tick(vec![p(AgentRole::Builder, "a", event)]));
    }
    e.finalize();
    assert_eq!(e.stream().len(), 8);
    assert!(out.iter().any(MidiEvent::is_note_off));
}

#[test]
fn winner_takes_all_keeps_note_offs() {
    let out = ConflictResolver::winner_takes_all().resolve(vec![
        p(AgentRole::Explorer, "e", MidiEvent::note_off(0, 0, 60, 0)),
        p(AgentRole::Conductor, "c", MidiEvent::note_on(0, 0, 64, 90)),
    ]);
    assert_eq!(out.len(), 2);
}

#[test]
fn muting_does_not_strand_a_sounding_note() {
    let mut e = band(4);
    e.tick(vec![p(
        AgentRole::Builder,
        "a",
        MidiEvent::note_on(0, 0, 60, 90),
    )]);
    e.set_muted("a", true);
    let out = e.tick(vec![p(
        AgentRole::Builder,
        "a",
        MidiEvent::note_off(0, 0, 60, 0),
    )]);
    assert_eq!(out.len(), 1);
}

#[test]
fn strict_does_not_claim_a_check_it_does_not_make() {
    assert!(!HarmonicValidator::strict(KeySignature::c_major()).reject_parallel);
}

#[test]
fn nearest_scale_tone_is_the_nearest_midi_note() {
    for root in 0..12 {
        for mode in [Mode::Major, Mode::Minor] {
            let k = KeySignature::new(root, mode);
            for n in 0..=127u8 {
                // Plain search: smallest distance, the higher note on a tie.
                let want = (0..=127u8)
                    .filter(|&c| k.contains(c))
                    .min_by_key(|&c| (c.abs_diff(n), c < n))
                    .unwrap();
                assert_eq!(k.nearest_scale_tone(n), want, "{} {n}", k.name());
            }
        }
    }
}

#[test]
fn impossible_values_do_not_panic() {
    assert_eq!(TempoTracker::new(120.0, 0).beat(), 0);
    assert_eq!(HarmonicValidator::interval(200, 100), -100);
    assert_eq!(HarmonicValidator::interval(0, 255), 127);
}
