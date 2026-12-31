#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    classic_client_api
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn local_presence_follows_shared_file_not_download_bytes() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.performance_inputs
            .movie_file_ids
            .extend([(11, 700), (12, 700), (13, 701)]);
        sim.performance_inputs.local_movie_files.insert(700);
        sim.playable_movies.extend([12, 13]);
    }
    env.exec(
        r#"
        A_Admin.SetMovieDownloadProgress(13, false, 50, 50)
        assert(IsMovieLocal(11) and IsMovieLocal(12) and not IsMovieLocal(13))
        assert(not IsMoviePlayable(11) and IsMoviePlayable(12) and IsMoviePlayable(13))
    "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .performance_inputs
        .local_movie_files
        .remove(&700);
    env.exec("assert(not IsMovieLocal(11) and not IsMovieLocal(12) and IsMoviePlayable(12))")
        .unwrap();
}

#[test]
fn complete_download_without_movie_record_is_not_local() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        -- Partial control: incomplete row, not local.
        A_Admin.SetMovieDownloadProgress(4243, false, 40, 100)
        local partial_in_progress, partial_downloaded, partial_total =
            GetMovieDownloadProgress(4243)
        assert(partial_in_progress == false, "partial inProgress byte")
        assert(partial_downloaded == 40, "partial downloaded bytes")
        assert(partial_total == 100, "partial total bytes")
        assert(select("#", IsMovieLocal(4243)) == 1, "partial IsMovieLocal arity")
        assert(IsMovieLocal(4243) == false, "partial row must not be local")

        -- Complete nonempty row, but no movie record exists for it.
        A_Admin.SetMovieDownloadProgress(4242, false, 100, 100)
        local in_progress, downloaded, total = GetMovieDownloadProgress(4242)
        assert(in_progress == false, "complete inProgress byte")
        assert(downloaded == 100, "complete downloaded bytes")
        assert(total == 100, "complete total bytes")
        assert(select("#", IsMovieLocal(4242)) == 1, "complete IsMovieLocal arity")
        assert(
            IsMovieLocal(4242) == false,
            "R88h274: complete download lacking a movie record must not be local"
        )
    "##,
    )
    .unwrap();
}
