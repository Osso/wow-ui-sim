//! The typed stack access of the bridge, without the simulator.

use rilua::vm::table::Table;
use rilua::{Lua, LuaApiMut, Val};
use sim_lua_bridge::{
    FrameArena, FrameObject, FrameRef, FromStack, IntoStack, MultiValue, TableBuilder,
    create_frame_table,
};

#[test]
fn from_stack_extracts_numbers_and_negative_indices() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();

    state.push(Val::Num(42.5));
    state.push(Val::Num(99.0));
    state.push(Val::Num(7.0));

    assert_eq!(f64::from_stack(state, 1).unwrap(), 42.5);
    assert_eq!(i64::from_stack(state, 2).unwrap(), 99);
    assert_eq!(u32::from_stack(state, -1).unwrap(), 7);
    assert_eq!(Option::<u32>::from_stack(state, -1).unwrap(), Some(7));
    assert_eq!(Val::from_stack(state, 1).unwrap(), Val::Num(42.5));
}

#[test]
fn from_stack_bool_matches_lua_truthiness() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();

    state.push(Val::Nil);
    state.push(Val::Bool(false));
    state.push(Val::Bool(true));
    state.push(Val::Num(0.0));
    let text = state.gc.intern_string(b"hi");
    state.push(Val::Str(text));

    assert!(!bool::from_stack(state, 1).unwrap());
    assert!(!bool::from_stack(state, 2).unwrap());
    assert!(bool::from_stack(state, 3).unwrap());
    assert!(bool::from_stack(state, 4).unwrap());
    assert!(bool::from_stack(state, 5).unwrap());
}

#[derive(Debug, PartialEq, Eq)]
struct TestFrame {
    label: String,
    visits: u32,
}

impl FrameObject for TestFrame {
    type Arena = TestFrameArena;
}

#[derive(Debug)]
struct TestFrameSlot {
    generation: u32,
    frame: Option<TestFrame>,
}

#[derive(Debug)]
struct TestFrameArena {
    slots: Vec<TestFrameSlot>,
}

impl FrameArena for TestFrameArena {
    type Frame = TestFrame;

    fn frame(&self, index: u32, generation: u32) -> Option<&Self::Frame> {
        let slot = self.slots.get(index as usize)?;
        if slot.generation != generation {
            return None;
        }
        slot.frame.as_ref()
    }

    fn frame_mut(&mut self, index: u32, generation: u32) -> Option<&mut Self::Frame> {
        let slot = self.slots.get_mut(index as usize)?;
        if slot.generation != generation {
            return None;
        }
        slot.frame.as_mut()
    }
}

#[test]
fn from_stack_extracts_backed_frame_refs_from_app_data() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();
    state.set_app_data(TestFrameArena {
        slots: vec![TestFrameSlot {
            generation: 3,
            frame: Some(TestFrame {
                label: "FrameA".to_string(),
                visits: 0,
            }),
        }],
    });

    let table_ref = create_frame_table(state, 0, 3);
    state.push(Val::Table(table_ref));

    let frame_ref = FrameRef::<TestFrameArena>::from_stack(state, 1).unwrap();
    assert_eq!(frame_ref.get(state).unwrap().label, "FrameA");

    frame_ref.get_mut(state).unwrap().visits += 1;
    assert_eq!(frame_ref.get(state).unwrap().visits, 1);
}

#[test]
fn from_stack_rejects_plain_tables_for_frame_refs() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();
    let table_ref = state.gc.alloc_table(Table::new());
    state.push(Val::Table(table_ref));

    let err = FrameRef::<TestFrameArena>::from_stack(state, 1)
        .unwrap_err()
        .to_string();
    assert!(err.contains("bad argument #1 (frame-backed table expected, got table)"));
}

#[test]
fn from_stack_rejects_missing_or_stale_frame_backing() {
    let mut missing_app_data_lua = Lua::new().unwrap();
    {
        let state = missing_app_data_lua.state_mut();
        let missing_app_data_ref = create_frame_table(state, 0, 3);
        state.push(Val::Table(missing_app_data_ref));
        let missing_app_data_err = FrameRef::<TestFrameArena>::from_stack(state, 1)
            .unwrap_err()
            .to_string();
        assert!(missing_app_data_err.contains("missing frame arena app_data"));
    }

    let mut stale_lua = Lua::new().unwrap();
    {
        let state = stale_lua.state_mut();
        state.set_app_data(TestFrameArena {
            slots: vec![TestFrameSlot {
                generation: 4,
                frame: Some(TestFrame {
                    label: "FrameA".to_string(),
                    visits: 0,
                }),
            }],
        });

        let stale_ref = create_frame_table(state, 0, 3);
        state.push(Val::Table(stale_ref));
        let stale_err = FrameRef::<TestFrameArena>::from_stack(state, 1)
            .unwrap_err()
            .to_string();
        assert!(stale_err.contains("missing frame for backing (0, 3)"));
    }
}

#[test]
fn into_stack_pushes_u64_ids_losslessly() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();
    let id = 4_294_967_297_u64;

    assert_eq!(id.into_stack(state).unwrap(), 1);
    assert_eq!(i64::from_stack(state, 1).unwrap(), id as i64);
}

#[test]
fn multivalue_roundtrips_variable_values() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();
    let save_top = state.top;

    assert_eq!(("alpha", 42_i32, true).into_stack(state).unwrap(), 3);

    let values = MultiValue::from_stack(state, 1).unwrap();
    assert_eq!(values.len(), 3);

    state.top = save_top;
    assert_eq!(values.into_stack(state).unwrap(), 3);
    assert_eq!(String::from_stack(state, 1).unwrap(), "alpha");
    assert_eq!(i32::from_stack(state, 2).unwrap(), 42);
    assert!(bool::from_stack(state, 3).unwrap());
}

#[test]
fn table_builder_rejects_multi_value_entries() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();
    let save_top = state.top;

    let err = match TableBuilder::new(state).set("bad", ("left", "right")) {
        Ok(_) => panic!("table builder unexpectedly accepted a multi-value entry"),
        Err(err) => err.to_string(),
    };

    assert!(err.contains("table builder values must push exactly 0 or 1 Lua values, got 2"));
    assert_eq!(state.top, save_top);
}
