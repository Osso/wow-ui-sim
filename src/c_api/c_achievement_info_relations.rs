//! Achievement relations projected only from explicitly supplied simulator state.
use super::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_AchievementInfo")?;
    use crate::client_profile::{ACTIVE, ClientProfile};
    // Forever AchievementInfoDocumentation.lua:50–61.
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        table_set_rust_fn_static(
            state,
            namespace,
            "IsGuildAchievement",
            query_guild_achievement,
        )?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSupercedingAchievements",
        query_superceding_achievements,
    )
}

fn read_achievement_id(
    state: &LuaState,
    caller: &str,
    tolerate_missing: bool,
) -> LuaResult<Option<i32>> {
    let value = stack_val(state, 1);
    // AllowedWhenUntainted: authenticate before validation, without changing taint.
    #[cfg(feature = "retail-12-1-0")]
    let value = rilua::table_security::unwrap_secret(state, value)?;
    // Lane retail-ui84 (INFERRED): the boolean guild predicate tolerates a
    // missing argument (answers false) so the original bootstrap consumer
    // (`Blizzard_AchievementUI_Bootstrap.lua:22`) keeps its guard shape.
    // `GetSupercedingAchievements` stays strict per its existing probe
    // contract (`get_superceding_achievements_requires_a_number`).
    if tolerate_missing && matches!(value, Val::Nil) {
        return Ok(None);
    }
    let Val::Num(number) = value else {
        return Err(rilua::runtime_error(format!(
            "C_AchievementInfo.{caller}: achievementID must be a number"
        )));
    };
    let in_range = (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number);
    let represented = number.is_finite() && number.fract() == 0.0 && in_range;
    Ok(represented.then(|| number as i32))
}

fn query_superceding_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = read_achievement_id(state, "GetSupercedingAchievements", false)?;
    let relations = {
        let sim = borrow_state(state)?;
        achievement_id
            .and_then(|id| sim.achievement_superceding.get(&id))
            .cloned()
            .unwrap_or_default()
    };
    let result = create_table(state);
    state.push(result);
    for (index, id) in relations.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    Ok(1)
}

fn query_guild_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_achievement_id(state, "IsGuildAchievement", true)?;
    let sim = borrow_state(state)?;
    let guild = id.is_some_and(|id| {
        sim.achievements
            .get(&id)
            .is_some_and(|record| record.is_guild)
            || (crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail
                && RETAIL_GUILD_ACHIEVEMENTS.binary_search(&id).is_ok())
    });
    drop(sim);
    state.push(Val::Bool(guild));
    Ok(1)
}

// Retail 12.1.5.70688 Achievement rows in descendants of Guild category 15076.
const RETAIL_GUILD_ACHIEVEMENTS: &[i32] = &[
    4860, 4861, 4912, 4913, 4943, 4944, 4945, 4946, 4947, 4948, 4949, 4950, 4952, 4955, 4985, 4986,
    4987, 4988, 4989, 4997, 5009, 5010, 5011, 5012, 5013, 5014, 5015, 5016, 5017, 5018, 5019, 5020,
    5021, 5022, 5023, 5024, 5025, 5026, 5027, 5029, 5030, 5031, 5032, 5035, 5036, 5037, 5038, 5039,
    5040, 5041, 5042, 5043, 5044, 5045, 5046, 5047, 5048, 5049, 5050, 5051, 5052, 5053, 5054, 5055,
    5056, 5057, 5058, 5059, 5067, 5068, 5069, 5070, 5071, 5072, 5073, 5074, 5075, 5076, 5077, 5078,
    5079, 5080, 5081, 5082, 5084, 5086, 5087, 5088, 5089, 5090, 5091, 5092, 5095, 5096, 5097, 5098,
    5099, 5100, 5101, 5102, 5103, 5104, 5105, 5106, 5110, 5111, 5112, 5113, 5114, 5124, 5126, 5127,
    5128, 5129, 5130, 5131, 5132, 5134, 5135, 5136, 5137, 5138, 5139, 5140, 5141, 5142, 5143, 5144,
    5145, 5151, 5152, 5153, 5154, 5155, 5156, 5157, 5158, 5159, 5160, 5161, 5162, 5163, 5164, 5165,
    5166, 5167, 5168, 5169, 5170, 5171, 5172, 5173, 5174, 5175, 5176, 5177, 5178, 5179, 5184, 5185,
    5186, 5187, 5188, 5194, 5195, 5196, 5198, 5201, 5203, 5239, 5240, 5241, 5244, 5263, 5264, 5265,
    5273, 5274, 5275, 5362, 5407, 5408, 5409, 5410, 5411, 5420, 5421, 5422, 5425, 5429, 5430, 5431,
    5432, 5433, 5434, 5435, 5436, 5437, 5438, 5439, 5440, 5441, 5457, 5459, 5460, 5461, 5462, 5463,
    5464, 5465, 5466, 5467, 5468, 5492, 5770, 5771, 5780, 5781, 5782, 5783, 5784, 5785, 5812, 5840,
    5892, 5983, 5984, 5985, 6120, 6121, 6122, 6123, 6125, 6126, 6182, 6532, 6533, 6624, 6625, 6626,
    6628, 6629, 6632, 6633, 6634, 6641, 6642, 6643, 6644, 6664, 6666, 6668, 6669, 6670, 6675, 6676,
    6677, 6678, 6679, 6680, 6681, 6682, 6700, 6701, 6702, 6703, 6708, 6709, 6764, 6766, 6767, 6768,
    6769, 6770, 6771, 6772, 6921, 7434, 7444, 7445, 7446, 7447, 7448, 7449, 7843, 7844, 8137, 8138,
    8139, 8140, 8257, 8258, 8510, 8511, 8512, 8513, 8708, 8789, 8790, 9369, 9370, 9371, 9372, 9373,
    9374, 9375, 9376, 9388, 9397, 9399, 9416, 9417, 9418, 9420, 9421, 9424, 9648, 9649, 9650, 9651,
    9669, 10175, 10176, 10380, 10854, 10855, 10856, 10857, 10858, 10859, 10860, 10861, 10862,
    10863, 10864, 10865, 10866, 10868, 11225, 11226, 11227, 11228, 11238, 11239, 11403, 11404,
    11405, 11428, 11782, 11783, 11784, 12112, 12113, 12258, 12537, 12542, 12543, 12999, 13000,
    13001, 13002, 13003, 13004, 13005, 13006, 13007, 13008, 13010, 13074, 13319, 13320, 13321,
    13326, 13327, 13420, 13421, 13423, 13424, 13734, 13740, 13787, 13788, 13893, 14039, 14040,
    14071, 14072, 14200, 14379, 14380, 14381, 14382, 14383, 14384, 14385, 14459, 14649, 14650,
    14652, 14720, 15182, 15183, 15184, 15185, 15196, 15197, 15472, 15473, 15474, 15475, 15476,
    16356, 16357, 16358, 16797, 16798, 17096, 17097, 17098, 17099, 17100, 17101, 17102, 17103,
    17116, 17118, 18176, 18177, 18178, 18179, 19387, 19388, 19389, 19392, 40256, 40257, 40258,
    40259, 41289, 41290, 41292, 41296, 41620, 41621, 41622, 41623, 61493, 61595, 61596, 61597,
    61598, 61599, 61600, 61601, 61602, 61603, 61604, 61605, 61606, 61607, 61608, 61609, 61610,
    61611, 61612, 61613, 61614, 61615, 61616, 61617, 61618, 61619, 61620, 61621, 61622, 61623,
    63242, 63246, 63247, 63646, 63647, 63648, 63652, 63686, 63687, 63688, 64167, 64168, 64169,
];
