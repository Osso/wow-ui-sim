//! The widget sets that stock Lua registers by a fixed ID, and the demo quest widgets.
use super::{IconAndTextRecord, UiWidgetInputs, WidgetId, WidgetSetEntry, WidgetSetRecord};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::quest_surface::data::WORLD_QUESTS;

/// Set ID and vertical padding of the `UiWidgetSet` rows (Retail 12.1.5.70783, PTR
/// 12.1.7.70493, Forever 1.60.1.70707, Mists 5.5.4.70268, Era 1.15.9.70003) that stock
/// Lua registers by a fixed ID; the layout direction is 0 in all of them. Without the
/// row a container never registers, and a widget that is supplied later stays invisible.
fn stock_sets() -> &'static [(u32, f64)] {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => &[
            (1, 0.0),
            (2, 4.0),
            (240, 0.0),
            (249, 0.0),
            (252, 0.0),
            (283, 0.0),
            (514, 0.0),
            (563, 0.0),
            (676, 0.0),
        ],
        ClientProfile::WowForever => &[
            (1, 0.0),
            (2, 4.0),
            (240, 0.0),
            (249, 0.0),
            (252, 0.0),
            (283, 0.0),
            (514, 0.0),
        ],
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => {
            &[(1, 0.0), (2, 0.0)]
        }
        ClientProfile::Wrath => &[],
    }
}

fn empty_set(vertical_padding: f64) -> WidgetSetRecord {
    WidgetSetRecord {
        layout_direction: 0,
        vertical_padding,
        widgets: Vec::new(),
    }
}

pub(crate) fn initial_widget_inputs() -> UiWidgetInputs {
    let mut inputs = UiWidgetInputs::default();
    for (id, vertical_padding) in stock_sets() {
        let key = WidgetId::from_number(f64::from(*id));
        inputs.sets.insert(key, empty_set(*vertical_padding));
    }
    seed_demo_world_quest_widgets(&mut inputs);
    inputs
}

fn seed_demo_world_quest_widgets(inputs: &mut UiWidgetInputs) {
    // Tooltip, BehindIcon, AdventureMapDetails are the existing demo consumers.
    // IDs retain the old fixture values; this is not a native quest association.
    for quest in WORLD_QUESTS {
        for set_type in [0, 1, 2] {
            let set_id = f64::from(1_000_000 + quest.quest_id * 10 + set_type);
            inputs.quest_sets.insert((quest.quest_id, set_type), set_id);
            inputs
                .sets
                .insert(WidgetId::from_number(set_id), demo_set(set_id));
            inputs
                .icon_and_text
                .insert(WidgetId::from_number(set_id), demo_icon());
        }
    }
}

fn demo_set(widget_id: f64) -> WidgetSetRecord {
    WidgetSetRecord {
        layout_direction: 2,
        vertical_padding: 0.0,
        widgets: vec![WidgetSetEntry {
            widget_id,
            widget_type: 0,
            unit_token: None,
        }],
    }
}

fn demo_icon() -> IconAndTextRecord {
    IconAndTextRecord {
        state: 1,
        text: String::new(),
        tooltip: String::new(),
        dynamic_tooltip: String::new(),
        tooltip_loc: 0,
        shift_text_type: 0,
        widget_size_setting: 0.0,
        texture_kit: "Worldquest".into(),
        frame_texture_kit: String::new(),
        has_timer: false,
        order_index: 1.0,
        widget_tag: String::new(),
        in_anim_type: 0,
        out_anim_type: 0,
        widget_scale: 0,
        layout_direction: 0,
        model_scene_layer: 0,
        scripted_animation_effect_id: 0.0,
    }
}
