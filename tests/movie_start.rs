//! `StartMovie` and `StopMovie` of a MovieFrame. Contract: docs/specs/movie-start.md.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_movie_frame() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        Movie = CreateFrame("MovieFrame", nil, UIParent)
        Finished = 0
        Movie:SetScript("OnMovieFinished", function() Finished = Finished + 1 end)
        "#,
    )
    .unwrap();
    env
}

/// Movie 2 is in the `Movie` table of every client.
#[test]
fn a_start_without_a_video_file_fails_with_its_code() {
    env_with_movie_frame()
        .exec(
            r#"
            local function starts(code, ...)
                local results = {Movie:StartMovie(...)}
                assert(#results == 2 and results[1] == false and results[2] == code, tostring(results[2]))
                Movie:StopMovie()
            end
            starts(4, 2)
            starts(4, "2", true)
            starts(4, 2.9)
            starts(2, 999999)
            starts(2, -1)
            assert(Finished == 0, "no movie ran")
            local ok, message = pcall(Movie.StartMovie, Movie)
            local usage = "Usage: local success, returnCode = self:StartMovie(movieID [, looping])"
            assert(not ok and message:find(usage, 1, true), message)
            "#,
        )
        .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn a_start_by_name_reports_success_and_plays_nothing() {
    env_with_movie_frame()
        .exec(
            r#"
            local success, code = Movie:StartMovieByName("Interface\\Cinematics\\Logo")
            assert(success == true and code == 0)
            Movie:StopMovie()
            assert(Finished == 0, "no movie ran")
            assert(not pcall(Movie.StartMovieByName, Movie))
            assert(not pcall(Movie.StartMovieByName, Movie, "Logo", false, {}))
            "#,
        )
        .unwrap();
}

#[test]
fn stop_finishes_a_running_movie_once() {
    let env = env_with_movie_frame();
    env.state()
        .borrow_mut()
        .movie_playback
        .start_results
        .insert(2, 0);
    env.exec(
        r#"
        local success, code = Movie:StartMovie(2)
        assert(success == true and code == 0)
        assert(Finished == 0)
        assert(select('#', Movie:StopMovie()) == 0)
        assert(Finished == 1)
        Movie:StopMovie()
        assert(Finished == 1)
        "#,
    )
    .unwrap();
}
