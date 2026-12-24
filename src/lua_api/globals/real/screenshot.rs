//! `Screenshot()` of world and Glue: the pending picture, and its file and result.
//! See `docs/specs/screenshot.md`.

use std::path::{Path, PathBuf};

use image::RgbaImage;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::cvars::CVarStorage;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::{SimState, WowLuaEnv, client_events};
use crate::screenshot_output::{ScreenshotEncoding, game_screenshot_stem, save_game_screenshot};

#[derive(Default)]
pub(crate) struct ScreenshotState {
    /// The newest call that no host has taken. An older call ends without an event.
    pending: Option<ScreenshotRequest>,
    /// A host renders the pictures of this UI environment.
    has_host: bool,
}

/// One `Screenshot()` call, with the settings that the call read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenshotRequest {
    /// `None`: a CVar value that the client does not accept.
    encoding: Option<ScreenshotEncoding>,
    glue: bool,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "Screenshot", screenshot)
}

fn screenshot(state: &mut LuaState) -> LuaResult<u32> {
    let glue = borrow_state(state)?.screen_kind.is_glue();
    if let Some(event) = started_event(glue) {
        client_events::signal(state, event, &[])?;
    }
    let mut sim = borrow_state_mut(state)?;
    let encoding = read_encoding(&sim.cvars);
    sim.screenshot.pending = Some(ScreenshotRequest { encoding, glue });
    Ok(0)
}

/// VERIFIED: Mists Glue sends no STARTED event. INFERRED: Era and Anniversary
/// follow Mists, PTR and Forever follow Retail.
fn started_event(glue: bool) -> Option<&'static str> {
    if !glue {
        return Some("SCREENSHOT_STARTED");
    }
    let mainline = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    mainline.then_some("GLUE_SCREENSHOT_STARTED")
}

fn result_event(glue: bool, saved: bool) -> &'static str {
    match (glue, saved) {
        (false, true) => "SCREENSHOT_SUCCEEDED",
        (false, false) => "SCREENSHOT_FAILED",
        (true, true) => "GLUE_SCREENSHOT_SUCCEEDED",
        (true, false) => "GLUE_SCREENSHOT_FAILED",
    }
}

fn read_encoding(cvars: &CVarStorage) -> Option<ScreenshotEncoding> {
    let format = cvars.get("screenshotFormat")?;
    let quality = cvars.get("screenshotQuality")?;
    ScreenshotEncoding::from_cvars(&format, &quality)
}

impl WowLuaEnv {
    /// Declare that the host renders the pictures of `Screenshot()`. A new UI
    /// environment needs the call again. Without a host each call fails.
    pub fn set_screenshot_host(&self) {
        self.state().borrow_mut().screenshot.has_host = true;
    }

    /// Take the pending call. A later `Screenshot()` then makes its own request.
    pub fn take_screenshot_request(&self) -> Option<ScreenshotRequest> {
        self.state().borrow_mut().screenshot.pending.take()
    }

    /// Save the picture of `request`, or report why there is none. The result
    /// event arrives at the next timer pass.
    pub fn complete_screenshot(
        &self,
        request: ScreenshotRequest,
        picture: Result<&RgbaImage, String>,
    ) {
        complete(&mut self.state().borrow_mut(), request, picture);
    }
}

/// At a timer pass, fail the pending call of an environment that has no host.
pub(crate) fn end_unhosted(state: &mut SimState) {
    if state.screenshot.has_host {
        return;
    }
    if let Some(request) = state.screenshot.pending.take() {
        let reason = "no host renders a picture".to_string();
        complete(state, request, Err(reason));
    }
}

fn complete(state: &mut SimState, request: ScreenshotRequest, picture: Result<&RgbaImage, String>) {
    let saved = picture.and_then(|image| save(&state.session_wtf_path, request, image));
    match &saved {
        Ok(path) => {
            crate::logging::eprintln_elapsed(&format!("Screenshot saved to {}", path.display()))
        }
        Err(error) => crate::logging::eprintln_elapsed(&format!("Screenshot failed: {error}")),
    }
    state
        .events
        .push_simple(result_event(request.glue, saved.is_ok()));
}

fn save(session: &Path, request: ScreenshotRequest, image: &RgbaImage) -> Result<PathBuf, String> {
    let encoding = request
        .encoding
        .ok_or("screenshotFormat or screenshotQuality has a value that is not accepted")?;
    let stem = game_screenshot_stem()?;
    save_game_screenshot(image, &session.join("Screenshots"), &stem, encoding)
}
