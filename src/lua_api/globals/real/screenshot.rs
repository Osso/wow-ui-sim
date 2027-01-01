use crate::lua_api::WowLuaEnv;
use image::RgbaImage;
pub use sim_base::lua_api::globals::real::screenshot::ScreenshotRequest;
use sim_loading::lua_api::globals::real::screenshot::complete;
pub(crate) use sim_loading::lua_api::globals::real::screenshot::end_unhosted;
pub(crate) use sim_loading::lua_api::globals::real::screenshot::register;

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
