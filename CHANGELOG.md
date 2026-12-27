# Changelog

## 0.2.0

- Asynchronous mode keeps proposals until the next weak beat instead of dropping them; `finalize` writes out what is still held.
- `winner_takes_all` and muting no longer drop note-offs.
- `nearest_scale_tone` returns the nearest MIDI note, not a pitch class.
- `HarmonicValidator::strict` no longer sets `reject_parallel`, which `validate` never read.
- Zero ticks per beat and interval arguments above 127 no longer panic.
- README describes the API that exists.
