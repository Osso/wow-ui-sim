//! [`FromStack`] trait and implementations for extracting typed values
//! from the rilua call stack.

use std::marker::PhantomData;

use rilua::LuaError;
use rilua::LuaResult;
use rilua::RuntimeError;
use rilua::Val;
use rilua::vm::state::LuaState;

use super::number::{NumberKind, coerce_number};
use super::table_builder::FrameIdentity;

// ---------------------------------------------------------------------------
// Stack helpers
// ---------------------------------------------------------------------------

/// Convert a 1-based Lua argument index to the absolute stack slot.
///
/// rilua sets `state.base` to the first register of the current frame
/// (register 0 = first argument). A 1-based index therefore maps to
/// `base + index - 1`.
///
/// Negative indices count from the top:
/// `-1` is `state.top - 1`, etc.
#[inline]
pub(crate) fn abs_index(state: &LuaState, index: i32) -> usize {
    if index > 0 {
        state.base + (index as usize) - 1
    } else if index < 0 {
        (state.top as isize + index as isize) as usize
    } else {
        // 0 is not a valid Lua stack index; treat as out-of-bounds.
        usize::MAX
    }
}

/// Return the `Val` at a (1-based or negative) stack position.
///
/// Returns `Val::Nil` for out-of-bounds positions.
#[inline]
pub fn stack_val(state: &LuaState, index: i32) -> Val {
    let abs = abs_index(state, index);
    if abs < state.stack.len() && abs < state.top {
        state.stack[abs]
    } else {
        Val::Nil
    }
}

// ---------------------------------------------------------------------------
// FromStack trait
// ---------------------------------------------------------------------------

/// Extract a typed value from a rilua call frame at a given argument position.
///
/// Positions are **1-based** (Lua convention): 1 = first argument, 2 = second, etc.
/// Negative positions count from the top of the stack (-1 = top).
///
/// Implementations produce descriptive errors that include the position and
/// the actual type name, matching the style of PUC-Rio's `luaL_checktype`.
pub trait FromStack: Sized {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self>;
}

/// Extract the `self` receiver for a frame-backed method call.
pub trait FromMethodSelf<'a>: Sized {
    fn from_method_self(state: &'a mut LuaState, index: i32) -> LuaResult<Self>;
}

/// Associates a frame type with the arena that stores it.
pub trait FrameObject: Sized + 'static {
    type Arena: FrameArena<Frame = Self> + 'static;
}

// ---------------------------------------------------------------------------
// Frame-backed table extraction
// ---------------------------------------------------------------------------

/// Host-side arena API for frame-backed Lua tables.
pub trait FrameArena {
    type Frame;

    fn frame(&self, index: u32, generation: u32) -> Option<&Self::Frame>;
    fn frame_mut(&mut self, index: u32, generation: u32) -> Option<&mut Self::Frame>;
}

/// Typed handle to a frame-backed Lua table stored in host app data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRef<A: FrameArena + 'static> {
    index: u32,
    generation: u32,
    _marker: PhantomData<fn() -> A>,
}

impl<A: FrameArena + 'static> FrameRef<A> {
    pub fn index(&self) -> u32 {
        self.index
    }

    pub fn generation(&self) -> u32 {
        self.generation
    }

    pub fn get<'a>(&self, state: &'a LuaState) -> LuaResult<&'a A::Frame> {
        let arena = state
            .app_data::<A>()
            .ok_or_else(|| runtime_error("missing frame arena app_data for frame-backed table"))?;
        arena.frame(self.index, self.generation).ok_or_else(|| {
            runtime_error(format!(
                "missing frame for backing ({}, {})",
                self.index, self.generation
            ))
        })
    }

    pub fn get_mut<'a>(&self, state: &'a mut LuaState) -> LuaResult<&'a mut A::Frame> {
        let arena = state
            .app_data_mut::<A>()
            .ok_or_else(|| runtime_error("missing frame arena app_data for frame-backed table"))?;
        arena.frame_mut(self.index, self.generation).ok_or_else(|| {
            runtime_error(format!(
                "missing frame for backing ({}, {})",
                self.index, self.generation
            ))
        })
    }
}

impl<A: FrameArena + 'static> FromStack for FrameRef<A> {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        let val = stack_val(state, index);
        let Val::Table(table_ref) = val else {
            return Err(type_error(state, index, "frame-backed table"));
        };

        let backing = state
            .gc
            .tables
            .get(table_ref)
            .and_then(|table| {
                frame_identity_backing(state, table.get_int(0)).or_else(|| table.backing())
            })
            .ok_or_else(|| type_error(state, index, "frame-backed table"))?;

        let frame_ref = Self {
            index: backing.0,
            generation: backing.1,
            _marker: PhantomData,
        };
        let _ = frame_ref.get(state)?;
        Ok(frame_ref)
    }
}

fn frame_identity_backing(state: &LuaState, val: Val) -> Option<(u32, u32)> {
    match val {
        Val::Userdata(identity_ref) => state
            .gc
            .userdata
            .get(identity_ref)
            .and_then(|identity| identity.downcast_ref::<FrameIdentity>())
            .map(|identity| (identity.index, identity.generation)),
        Val::Table(identity_ref) => state
            .gc
            .tables
            .get(identity_ref)
            .and_then(|identity| identity.backing()),
        _ => None,
    }
}

impl<'a, T: FrameObject> FromMethodSelf<'a> for &'a T {
    fn from_method_self(state: &'a mut LuaState, index: i32) -> LuaResult<Self> {
        let frame_ref = FrameRef::<T::Arena>::from_stack(state, index)?;
        frame_ref.get(state)
    }
}

impl<'a, T: FrameObject> FromMethodSelf<'a> for &'a mut T {
    fn from_method_self(state: &'a mut LuaState, index: i32) -> LuaResult<Self> {
        let frame_ref = FrameRef::<T::Arena>::from_stack(state, index)?;
        frame_ref.get_mut(state)
    }
}

// ---------------------------------------------------------------------------
// Passthrough: Val
// ---------------------------------------------------------------------------

impl FromStack for Val {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        Ok(stack_val(state, index))
    }
}

// ---------------------------------------------------------------------------
// ()
// ---------------------------------------------------------------------------

impl FromStack for () {
    /// Always succeeds; extracts nothing.
    fn from_stack(_state: &LuaState, _index: i32) -> LuaResult<Self> {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// bool
// ---------------------------------------------------------------------------

impl FromStack for bool {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        match stack_val(state, index) {
            Val::Bool(b) => Ok(b),
            Val::Nil => Ok(false),
            _ => Ok(true),
        }
    }
}

// ---------------------------------------------------------------------------
// f64
// ---------------------------------------------------------------------------

impl FromStack for f64 {
    /// No range test: the callers store doubles as well as client floats.
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        let value = stack_val(state, index);
        coerce_number(state, value).ok_or_else(|| type_error(state, index, "number"))
    }
}

impl FromStack for f32 {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        let number = checked_number(state, stack_val(state, index), index, NumberKind::Float)?;
        Ok(number as f32)
    }
}

// ---------------------------------------------------------------------------
// Integer types
// ---------------------------------------------------------------------------

/// The number of an argument in the range of its type. The fraction stays for the caller to cut.
fn checked_number(state: &LuaState, value: Val, index: i32, kind: NumberKind) -> LuaResult<f64> {
    if value.is_nil() {
        return Err(type_error(state, index, "number"));
    }
    kind.check(coerce_number(state, value))
        .map_err(|reason| argument_error(state, index, &reason))
}

impl FromStack for i64 {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        let number = f64::from_stack(state, index)?.trunc();
        let integer = number as i64;
        if integer as f64 != number {
            return Err(type_error(state, index, "integer"));
        }
        Ok(integer)
    }
}

pub fn val_to_i32(state: &LuaState, value: Val, index: i32) -> LuaResult<i32> {
    checked_number(state, value, index, NumberKind::Int32).map(|number| number as i32)
}

impl FromStack for i32 {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        val_to_i32(state, stack_val(state, index), index)
    }
}

impl FromStack for u32 {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        checked_number(state, stack_val(state, index), index, NumberKind::Uint32)
            .map(|number| number as u32)
    }
}

// ---------------------------------------------------------------------------
// String
// ---------------------------------------------------------------------------

impl FromStack for String {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        match stack_val(state, index) {
            Val::Str(str_ref) => {
                let bytes = state
                    .gc
                    .string_arena
                    .get(str_ref)
                    .map(|s| s.data())
                    .ok_or_else(|| {
                        runtime_error(format!("string at argument {index} has been collected"))
                    })?;
                std::str::from_utf8(bytes).map(str::to_owned).map_err(|_| {
                    runtime_error(format!("string at argument {index} is not valid UTF-8"))
                })
            }
            _ => Err(type_error(state, index, "string")),
        }
    }
}

// ---------------------------------------------------------------------------
// Option<T>
// ---------------------------------------------------------------------------

impl<T: FromStack> FromStack for Option<T> {
    /// Returns `None` for nil or absent stack positions; `Some(T)` otherwise.
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        match stack_val(state, index) {
            Val::Nil => Ok(None),
            _ => Ok(Some(T::from_stack(state, index)?)),
        }
    }
}

impl<A: FromStack, B: FromStack> FromStack for (A, B) {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        Ok((
            A::from_stack(state, index)?,
            B::from_stack(state, index + 1)?,
        ))
    }
}

impl<A: FromStack, B: FromStack, C: FromStack> FromStack for (A, B, C) {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        Ok((
            A::from_stack(state, index)?,
            B::from_stack(state, index + 1)?,
            C::from_stack(state, index + 2)?,
        ))
    }
}

impl<A: FromStack, B: FromStack, C: FromStack, D: FromStack> FromStack for (A, B, C, D) {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        Ok((
            A::from_stack(state, index)?,
            B::from_stack(state, index + 1)?,
            C::from_stack(state, index + 2)?,
            D::from_stack(state, index + 3)?,
        ))
    }
}

// ---------------------------------------------------------------------------
// Error helpers
// ---------------------------------------------------------------------------

/// The native `luaL_typerror` of the argument at `index`.
fn type_error(state: &LuaState, index: i32, expected: &str) -> LuaError {
    rilua::stdlib::type_error(state, abs_index(state, index) - state.base, expected)
}

fn argument_error(state: &LuaState, index: i32, reason: &str) -> LuaError {
    rilua::stdlib::arg_error(state, abs_index(state, index) - state.base + 1, reason)
}

fn runtime_error(msg: impl Into<String>) -> LuaError {
    LuaError::Runtime(RuntimeError {
        message: msg.into(),
        level: 1,
        traceback: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::FromStack;
    use rilua::LuaApiMut;
    use rilua::Val;

    #[test]
    fn numbers_come_from_text_and_integers_lose_the_fraction() {
        let mut lua = rilua::Lua::new().expect("lua should initialize");
        let state = lua.state_mut();
        let text = Val::Str(state.gc.intern_string(b" +7.9 "));
        let word = Val::Str(state.gc.intern_string(b"seven"));
        state.ensure_stack(state.base + 5);
        for value in [text, Val::Num(-1.9), word, Val::Num(1e300), Val::Nil] {
            state.push(value);
        }

        assert_eq!(i32::from_stack(state, 1).unwrap(), 7);
        assert_eq!(u32::from_stack(state, 1).unwrap(), 7);
        assert_eq!(i64::from_stack(state, 2).unwrap(), -1);
        assert_eq!(f64::from_stack(state, 1).unwrap(), 7.9);
        assert_eq!(Option::<i32>::from_stack(state, 5).unwrap(), None);
        for index in [3, 4, 5] {
            assert!(i32::from_stack(state, index).is_err());
            assert!(i64::from_stack(state, index).is_err());
            assert!(f32::from_stack(state, index).is_err());
        }
        let error = u32::from_stack(state, 2).unwrap_err().to_string();
        let text = "bad argument #2 (outside of expected range 0 to 4294967295)";
        assert!(error.contains(text), "{error}");
    }

    #[test]
    fn string_from_stack_validates_before_allocating_result() {
        let mut lua = rilua::Lua::new().expect("lua should initialize");
        let state = lua.state_mut();
        let key = state.gc.intern_string(b"hello");
        state.ensure_stack(state.base + 1);
        state.stack_set(state.base, Val::Str(key));
        state.top = state.base + 1;

        let value = String::from_stack(state, 1).expect("valid UTF-8 string should convert");

        assert_eq!(value, "hello");
    }

    #[test]
    fn string_from_stack_rejects_invalid_utf8_without_copying_first() {
        let mut lua = rilua::Lua::new().expect("lua should initialize");
        let state = lua.state_mut();
        let key = state.gc.intern_string(&[0xff]);
        state.ensure_stack(state.base + 1);
        state.stack_set(state.base, Val::Str(key));
        state.top = state.base + 1;

        let error = String::from_stack(state, 1).expect_err("invalid UTF-8 should fail");

        assert!(
            error.to_string().contains("not valid UTF-8"),
            "unexpected error: {error}"
        );
    }
}
