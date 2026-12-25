# EnumerateFrames

`EnumerateFrames([current])` walks the frames of the UI. Source: clean-room answer 249 (Retail 12.1.5.70688, Mists 5.5.4.70631).

## What it must do

- [ ] **VERIFIED:** It returns only `Frame` and derived types. Regions, animations, animation groups and ModelScene actors are left out (**INFERRED** for their constructors).
- [ ] **VERIFIED:** Forbidden frames are skipped for every caller; unnamed and hidden frames are returned.
- [ ] **VERIFIED:** An argument that is not a table gives the first frame. A table without a native object raises `EnumerateFrames: Couldn't find 'this' in current object`; an object that is not a frame raises `EnumerateFrames: Wrong current object type, expected frame`.
- [ ] **VERIFIED:** A forbidden frame as argument is accepted, and the walk goes on after it.

## Tests asserting this spec

- `tests/enumerate_frames.rs`

## Known gaps (current cycle)

- [ ] **VERIFIED:** The client moves a frame to the front of the list when it becomes visible and to the end when it becomes hidden, at the next UI update. The simulator uses creation order.
