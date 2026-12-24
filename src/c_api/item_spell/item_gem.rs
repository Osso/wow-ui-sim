use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string, val_to_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Default)]
struct Socket {
    id: u32,
    bonuses: Vec<u32>,
}

fn parse_number(field: &str) -> u32 {
    let field = field.trim();
    if let Some(hex) = field
        .strip_prefix("0x")
        .or_else(|| field.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16).unwrap_or(0)
    } else {
        field.parse().unwrap_or(0)
    }
}

fn parse_socket(link: &str, socket: usize) -> Socket {
    let Some((_, payload)) = link.split_once("item:") else {
        return Socket::default();
    };
    let payload = payload.split('|').next().unwrap_or(payload);
    let fields: Vec<&str> = payload.split(':').collect();
    let id = fields
        .get(2 + socket)
        .map_or(0, |field| parse_number(field));
    let main_count = fields.get(12).map_or(0, |field| parse_number(field)) as usize;
    let Some(mut position) = 13usize.checked_add(main_count) else {
        return Socket {
            id,
            bonuses: Vec::new(),
        };
    };
    let modifier_count = fields.get(position).map_or(0, |field| parse_number(field)) as usize;
    let Some(next) = modifier_count
        .checked_mul(2)
        .and_then(|n| position.checked_add(1 + n))
    else {
        return Socket {
            id,
            bonuses: Vec::new(),
        };
    };
    position = next;
    for index in 0..3 {
        let count = fields.get(position).map_or(0, |field| parse_number(field)) as usize;
        position += 1;
        let Some(end) = position.checked_add(count) else {
            break;
        };
        if end > fields.len() {
            break;
        }
        if index == socket {
            return Socket {
                id,
                bonuses: fields[position..end]
                    .iter()
                    .map(|field| parse_number(field))
                    .collect(),
            };
        }
        position = end;
    }
    Socket {
        id,
        bonuses: Vec::new(),
    }
}

fn find_owned_socket(state: &LuaState, query: &str, socket: usize) -> LuaResult<Socket> {
    let sim = borrow_state(state)?;
    let query = query.to_lowercase();
    let mut equipment: Vec<_> = sim.player.equipped_items.iter().collect();
    equipment.sort_unstable_by_key(|(slot, _)| *slot);
    for (_, item) in equipment {
        if sim
            .item_info(item.item_id)
            .is_some_and(|info| info.name.to_lowercase().starts_with(&query))
        {
            return Ok(Socket {
                id: item.gem_ids[socket],
                bonuses: Vec::new(),
            });
        }
    }
    let mut bags: Vec<_> = sim.bag_items.iter().collect();
    bags.sort_unstable_by_key(|(slot, _)| *slot);
    for (_, item) in bags {
        if sim
            .item_info(item.item_id)
            .is_some_and(|info| info.name.to_lowercase().starts_with(&query))
        {
            return Ok(item
                .hyperlink
                .as_deref()
                .map_or_else(Socket::default, |link| parse_socket(link, socket)));
        }
    }
    Ok(Socket::default())
}

// INFERRED (R88h122): the socket ID is available without a loaded gem record.
pub(super) fn get_item_gem_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let index = u32::from_stack(state, 2)?;
    if !(1..=3).contains(&index) {
        return Ok(0);
    }
    let index = (index - 1) as usize;
    let socket = query_socket(state, value, index)?;
    if socket.id == 0 {
        return Ok(0);
    }
    state.push(Val::Num(f64::from(socket.id)));
    Ok(1)
}

fn query_socket(state: &LuaState, value: Val, index: usize) -> LuaResult<Socket> {
    match value {
        Val::Str(_) => {
            let query =
                val_to_string(state, value).ok_or_else(|| runtime_error("invalid item string"))?;
            if query.contains("item:") {
                Ok(parse_socket(&query, index))
            } else if let Ok(id) = query.parse() {
                find_owned_socket_id(state, id, index)
            } else {
                find_owned_socket(state, &query, index)
            }
        }
        Val::Num(_) => {
            let id = super::parse_item_id_key(state, value)
                .ok_or_else(|| runtime_error("invalid item ID"))?;
            find_owned_socket_id(state, id, index)
        }
        _ => Err(runtime_error("C_Item.GetItemGemID: expected itemInfo")),
    }
}

fn find_owned_socket_id(state: &LuaState, id: u32, socket: usize) -> LuaResult<Socket> {
    let sim = borrow_state(state)?;
    let equipped = sim
        .player
        .equipped_items
        .iter()
        .filter(|(_, item)| item.item_id == id)
        .min_by_key(|(slot, _)| *slot);
    if let Some((_, item)) = equipped {
        return Ok(Socket {
            id: item.gem_ids[socket],
            bonuses: Vec::new(),
        });
    }
    let bag = sim
        .bag_items
        .iter()
        .filter(|(_, item)| item.item_id == id)
        .min_by_key(|(slot, _)| *slot);
    Ok(bag
        .and_then(|(_, item)| item.hyperlink.as_deref())
        .map_or_else(Socket::default, |link| parse_socket(link, socket)))
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn gem_ids_are_available_from_each_socket_even_before_item_data_loads() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local link = 'item:211993:7:22459:23094:0:0:0:0:80:70:0:12:0'
        assert(C_Item.GetItemGemID(link, 1) == 22459)
        assert(C_Item.GetItemGemID(link, 2) == 23094)
        assert(select('#', C_Item.GetItemGemID(link, 3)) == 0)
        assert(C_Item.GetItemGemID('item:211993:0:999999', 1) == 999999)
    "#,
        )
        .unwrap();
}

/// Gems without an item row on the client still have a name in the gem table.
pub(crate) fn lookup_gem(sim: &SimState, id: u32) -> Option<(&'static str, u8)> {
    if let Some(item) = sim.item_info(id) {
        return Some((item.name, item.quality));
    }
    let gems = sim_data::gem_items::GEMS;
    let index = gems.binary_search_by_key(&id, |gem| gem.0).ok()?;
    let (_, name, quality) = gems[index];
    Some((name, quality))
}

fn gem_link(id: u32, name: &str, quality: u8, bonuses: &[u32], level: i32, spec: u32) -> String {
    let mut fields = vec![id.to_string()];
    fields.extend((0..7).map(|_| String::new()));
    fields.push(if level == 0 {
        String::new()
    } else {
        level.to_string()
    });
    fields.push(if spec == 0 {
        String::new()
    } else {
        spec.to_string()
    });
    fields.extend([String::new(), String::new()]);
    fields.push(if bonuses.is_empty() {
        String::new()
    } else {
        bonuses.len().to_string()
    });
    fields.extend(bonuses.iter().map(u32::to_string));
    fields.extend((0..6).map(|_| String::new()));
    format!("|cnIQ{quality}:|Hitem:{}|h[{name}]|h|r", fields.join(":"))
}

pub(super) fn get_item_gem(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let query = match value {
        Val::Str(_) => {
            val_to_string(state, value).ok_or_else(|| runtime_error("invalid item string"))?
        }
        Val::Num(number) => number.to_string(),
        _ => return Err(runtime_error("C_Item.GetItemGem: expected item string")),
    };
    let index = f64::from_stack(state, 2)?;
    if !index.is_finite() || !(0.0..=u32::MAX as f64).contains(&index) {
        return Err(runtime_error(
            "C_Item.GetItemGem: socket index out of range",
        ));
    }
    if index == 0.0 || index >= 4.0 {
        return Ok(0);
    }
    let index = ((index - 1.0).trunc() as usize).min(2);
    let socket = if query.contains("item:") {
        parse_socket(&query, index)
    } else {
        find_owned_socket(state, &query, index)?
    };
    let gem = lookup_gem(&*borrow_state(state)?, socket.id);
    let Some((name, quality)) = gem else {
        return Ok(0);
    };
    let (level, spec) = {
        let sim = borrow_state(state)?;
        let player = &sim.player;
        let spec = usize::try_from(player.active_spec_index - 1)
            .ok()
            .and_then(|index| {
                crate::specializations::specs_for_class(player.class_index as u32).nth(index)
            })
            .map_or(0, |spec| spec.id);
        (player.level, spec)
    };
    let link = gem_link(socket.id, name, quality, &socket.bonuses, level, spec);
    let name = create_string(state, name);
    let link = create_string(state, &link);
    state.push(name);
    state.push(link);
    Ok(2)
}
