//! One sorted recipient list per key press: the focused EditBox, the keyboard
//! frames and the binding handler (clean-room answer 170).

use std::cmp::Reverse;

use rilua::LuaApiMut;

use super::{WowLuaEnv, is_arrow_key, printable_text_for_editbox_key, unmodified_key_name};
use crate::Result;
use crate::lua_api::frame::methods::forbidden_aspects::read_keyboard_input_propagation;
use crate::lua_api::methods::create_string;
use crate::lua_api::script_helpers::{get_dispatch_script, get_scripts_for_dispatch};
use crate::lua_api::sim_substates::PendingRelease;
use crate::widget::WidgetType;

pub(super) struct KeyPress<'a> {
    /// The key with the modifier prefix that the input named. Scripts get
    /// `name()` and read the modifiers with `IsControlKeyDown` and the others.
    pub(super) key: &'a str,
    pub(super) text: Option<&'a str>,
    pub(super) repeat: bool,
}

impl KeyPress<'_> {
    /// The key alone: the script argument, and what the release is stored under.
    pub(super) fn name(&self) -> &str {
        unmodified_key_name(self.key)
    }

    /// SHIFT, CTRL and ALT change nothing for these in a focused EditBox.
    pub(super) fn editbox_key(&self) -> &str {
        match self.name() {
            name @ ("ENTER" | "ESCAPE" | "TAB") => name,
            _ => self.key,
        }
    }
}

#[derive(Clone, Copy)]
enum Recipient {
    EditBox(u64),
    Frame(u64),
    Binding,
}

/// What a recipient did with a key press.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Offer {
    Forwarded,
    Consumed,
    /// Consumed, and no character follows.
    ConsumedCharacter,
}

impl WowLuaEnv {
    /// Offer the press to one recipient after another until one consumes it.
    /// The character is a separate event: the EditBox that had the focus at the
    /// press gets it, whoever took the key (INFERRED).
    pub(super) fn route_key(&self, press: &KeyPress) -> Result<()> {
        let editbox = self
            .focused_editbox()
            .filter(|&fid| self.editbox_takes_key(fid, press.key));
        let mut offer = Offer::Forwarded;
        for recipient in self.key_recipients(editbox) {
            offer = self.offer_key(recipient, press)?;
            if offer != Offer::Forwarded {
                break;
            }
        }
        let typed = editbox.filter(|_| offer != Offer::ConsumedCharacter);
        let Some(fid) = typed else {
            return Ok(());
        };
        match printable_text_for_editbox_key(press.editbox_key(), press.text) {
            Some(printable) => self.editbox_insert_text(fid, &printable),
            None => Ok(()),
        }
    }

    /// Alt-arrow mode leaves unmodified arrows to the other recipients.
    fn editbox_takes_key(&self, fid: u64, key: &str) -> bool {
        let state = self.state.borrow();
        let Some(frame) = state.widgets.get(fid) else {
            return false;
        };
        let requires_alt =
            is_arrow_key(unmodified_key_name(key)) && frame.editbox_alt_arrow_key_mode;
        !requires_alt || state.modifier_keys.alt || key.split('-').any(|modifier| modifier == "ALT")
    }

    /// Highest strata first, then highest level; the binding handler is last.
    /// Equal frames go in draw order, the top one first (INFERRED). The client
    /// also sorts by a grouping and an ordering field that are UNKNOWN.
    fn key_recipients(&self, editbox: Option<u64>) -> Vec<Recipient> {
        let mut ids = self.keyboard_frames();
        ids.extend(editbox);
        let state = self.state.borrow();
        ids.sort_by_key(|&id| {
            Reverse(
                state
                    .widgets
                    .get(id)
                    .map(|frame| (frame.frame_strata, frame.raised, frame.frame_level, id)),
            )
        });
        ids.into_iter()
            .map(|id| match editbox {
                Some(fid) if fid == id => Recipient::EditBox(id),
                _ => Recipient::Frame(id),
            })
            .chain([Recipient::Binding])
            .collect()
    }

    /// Visible frames with `EnableKeyboard(true)` and an `OnKeyDown` or
    /// `OnKeyUp` script. EditBoxes take keys through the focus only (INFERRED).
    fn keyboard_frames(&self) -> Vec<u64> {
        let enabled: Vec<u64> = {
            let state = self.state.borrow();
            let widgets = &state.widgets;
            widgets
                .iter_ids()
                .filter(|&id| {
                    widgets.get(id).is_some_and(|frame| {
                        frame.keyboard_enabled && frame.widget_type != WidgetType::EditBox
                    }) && widgets.is_ancestor_visible(id)
                })
                .collect()
        };
        let mut lua = self.lua.borrow_mut();
        let state = lua.state_mut();
        enabled
            .into_iter()
            .filter(|&id| {
                ["OnKeyDown", "OnKeyUp"]
                    .iter()
                    .any(|script| !get_scripts_for_dispatch(state, id, script).is_empty())
            })
            .collect()
    }

    fn offer_key(&self, recipient: Recipient, press: &KeyPress) -> Result<Offer> {
        match recipient {
            Recipient::EditBox(fid) => self.offer_to_editbox(fid, press),
            Recipient::Frame(fid) => self.offer_to_frame(fid, press),
            Recipient::Binding => self.offer_to_binding(press),
        }
    }

    fn offer_to_frame(&self, fid: u64, press: &KeyPress) -> Result<Offer> {
        if self.on_key_down_forwards(fid, press.name())? {
            return Ok(Offer::Forwarded);
        }
        self.save_release(press, PendingRelease::Frame(fid));
        Ok(Offer::Consumed)
    }

    fn offer_to_editbox(&self, fid: u64, press: &KeyPress) -> Result<Offer> {
        if self.on_key_down_forwards(fid, press.name())? {
            return Ok(Offer::Forwarded);
        }
        self.save_release(press, PendingRelease::EditBox(fid));
        self.run_editbox_key(fid, press.editbox_key())
    }

    /// No binding runs for a repeat. The binding stores its own release.
    fn offer_to_binding(&self, press: &KeyPress) -> Result<Offer> {
        if !press.repeat && self.run_key_binding(press.name())? {
            return Ok(Offer::Consumed);
        }
        Ok(Offer::Forwarded)
    }

    /// Run `OnKeyDown`. The key goes on when the script returns `true`, or when
    /// the frame propagates after the script.
    fn on_key_down_forwards(&self, fid: u64, key: &str) -> Result<bool> {
        let key_value = {
            let mut lua = self.lua.borrow_mut();
            create_string(lua.state_mut(), key)
        };
        let returned_true =
            self.fire_script_handler_returns_true(fid, "OnKeyDown", vec![key_value])?;
        let mut lua = self.lua.borrow_mut();
        Ok(returned_true || read_keyboard_input_propagation(lua.state_mut(), fid)?)
    }

    /// A repeat leaves the release with the recipient of the first press.
    fn save_release(&self, press: &KeyPress, pending: PendingRelease) {
        if press.repeat {
            return;
        }
        self.state
            .borrow_mut()
            .keybindings
            .pending_releases
            .insert(press.name().to_string(), pending);
    }

    /// The EditBox handlers and editing keys. A focused EditBox consumes the
    /// key whatever its handler returns (clean-room answer 131).
    fn run_editbox_key(&self, fid: u64, key: &str) -> Result<Offer> {
        let name = unmodified_key_name(key);
        if is_arrow_key(name) {
            self.dispatch_editbox_arrow(fid, key)?;
            return Ok(Offer::Consumed);
        }
        if matches!(name, "HOME" | "END") {
            self.move_editbox_caret(fid, key);
            return Ok(Offer::Consumed);
        }
        match key {
            "ESCAPE" => _ = self.fire_handler_returns_truthy(fid, "OnEscapePressed")?,
            "ENTER" => self.press_enter(fid)?,
            "TAB" => _ = self.fire_handler_returns_truthy(fid, "OnTabPressed")?,
            "SPACE" if self.fire_handler_returns_truthy(fid, "OnSpacePressed")? => {
                return Ok(Offer::ConsumedCharacter);
            }
            "BACKSPACE" => self.editbox_delete_text(fid, true)?,
            "DELETE" => self.editbox_delete_text(fid, false)?,
            _ => {}
        }
        Ok(Offer::Consumed)
    }

    /// Without `OnEnterPressed`, Enter types a newline in a multiline box. A box that blocks
    /// Lua text drops it (clean-room 266: VERIFIED on Retail, INFERRED on the other clients and
    /// that the key is Enter).
    fn press_enter(&self, fid: u64) -> Result<()> {
        let has_handler = {
            let mut lua = self.lua.borrow_mut();
            get_dispatch_script(lua.state_mut(), fid, "OnEnterPressed").is_some()
        };
        if has_handler {
            self.fire_handler_returns_truthy(fid, "OnEnterPressed")?;
            return Ok(());
        }
        let takes_newline = self
            .state
            .borrow()
            .widgets
            .get(fid)
            .is_some_and(|frame| frame.editbox_multi_line && !frame.editbox_rejects_lua_text());
        if takes_newline {
            self.editbox_insert_text(fid, "\n")?;
        }
        Ok(())
    }
}
