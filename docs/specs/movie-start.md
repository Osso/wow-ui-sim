# MovieFrame start and stop

The simulator has no video. `StartMovie` and `StopMovie` exist on every client, so that `MovieFrame.lua` takes its own path for a movie that does not start.

## What it must do

- [x] `StartMovie(movieID [, looping])` returns a Boolean and a code: `true, 0` for a start, else `false` and 1 to 4 (VERIFIED, R88ao and clean room answer 546: 1 Load DivX Failed, 2 Missing Rec, 3 Read File Failed, 4 Open Video Failed).
- [x] An ID that is not in the `Movie` table of the client gives `false, 2`.
- [x] A known movie gives `false, 4`: its file is absent. INFERRED: the native code of an absent file is UNKNOWN; an open failure can give 4.
- [x] A supplied host result (`movie_playback.start_results`) replaces both.
- [x] The ID is a number or a numeric text, truncated to a signed 32-bit integer. An invalid ID raises the usage text.
- [x] `StopMovie()` returns nothing. It runs `OnMovieFinished` once if the frame has a player, and not otherwise.
- [x] A supplied failure 1 or 3 leaves a player, which a later `StopMovie` finishes (VERIFIED for a failed start on Mists, R88ao). INFERRED: 2 and 4 leave none, because no file was opened.
- [x] Neither method sends `PLAY_MOVIE` or `STOP_MOVIE` (VERIFIED, answer 546).
- [ ] `StartMovieByName(name [, looping, resolution])` always returns `true, 0`, looks for no file and plays nothing (VERIFIED, answer 651m). A missing name and a resolution that is no 32-bit number raise the usage text.

## Known gaps

- `looping` has no effect, because nothing plays.

## Implementation inventory

- `crates/sim-frames/src/lua_api/frame/methods/widgets/movie.rs`: the three methods.
- `crates/sim-data-profile/data/blizzard/movies_<client>.rs`: the movie IDs, written by `tools/gen_movies.py`.

## Tests asserting this spec

- `tests/movie_start.rs`: codes, argument forms, one finish of a running movie.
- `tests/glue_login.rs`: the classic login screen with supplied results.
