#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, input: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&[input, script].join("\n")).unwrap();
}

const CALENDAR: &str = include_str!("fixtures/ui_fix_73/calendar.lua");

prefork_full_ui_case! {
fn calendar_name_repeated_sort(env: &WowLuaEnv) {
    replay(env, r#"local header,low,high='Name','Aria','Zora'
        local invites='[{"inviteId":"1","name":"Zora","className":"Warrior","guid":"Player-1-00000001","inviteStatus":5},{"inviteId":"2","name":"Aria","className":"Mage","guid":"Player-1-00000002","inviteStatus":1}]'"#, CALENDAR);
}
}

prefork_full_ui_case! {
fn calendar_status_repeated_sort(env: &WowLuaEnv) {
    replay(env, r#"local header,low,high='Status','Bryn','Rhea'
        local invites='[{"inviteId":"1","name":"Rhea","className":"Warrior","guid":"Player-1-00000001","inviteStatus":4},{"inviteId":"2","name":"Bryn","className":"Mage","guid":"Player-1-00000002","inviteStatus":2}]'"#, CALENDAR);
}
}

const TALENT: &str = include_str!("fixtures/ui_fix_73/talent.lua");
const DUNGEON: &str = include_str!("fixtures/ui_fix_73/dungeon.lua");
const GUILD: &str = include_str!("fixtures/ui_fix_73/guild.lua");

/// `amounts` is Lua code that gets the texts of the two ranks as `first` and `second`.
fn talent(env: &WowLuaEnv, node: u32, prerequisite: u32, entry: u32, amounts: &str) {
    replay(
        env,
        &format!(
            "local node,prerequisite,entry={node},{prerequisite},{entry}
            local function checkAmounts(first,second) {amounts} end"
        ),
        TALENT,
    );
}

prefork_full_ui_case! {
fn talent_tyrs_enforcer_rank_preview(env: &WowLuaEnv) {
    // The second rank adds 100% to the damage. Each number is cut to a whole number.
    talent(env, 81474, 81486, 102437, r#"
        local function damage(text) return tonumber((text:match('deal ([%d,]+) Holy damage'):gsub(',',''))) end
        local low,high=damage(first),damage(second)
        assert(low>0 and math.abs(high-2*low)<=1,first..' / '..second)
    "#);
}
}

prefork_full_ui_case! {
fn talent_consecration_rank_preview(env: &WowLuaEnv) {
    talent(env, 81485, 101927, 102450, r#"
        assert(first:find('its damage is increased by 15%',1,true),first)
        assert(second:find('its damage is increased by 30%',1,true),second)
    "#);
}
}

fn dungeon(env: &WowLuaEnv, id: i32, name: &str, rows: &[(&str, bool)]) {
    supply_dungeon_encounters(env, id, name, rows);
    let killed = rows.iter().filter(|(_, killed)| *killed).count();
    let bosses = rows
        .iter()
        .map(|(name, killed)| format!("{{{name:?},{killed}}}"))
        .collect::<Vec<_>>()
        .join(",");
    replay(
        env,
        &format!("local dungeon,dungeonName,killed,bosses={id},{name:?},{killed},{{{bosses}}}"),
        DUNGEON,
    );
}

fn supply_dungeon_encounters(env: &WowLuaEnv, id: i32, name: &str, rows: &[(&str, bool)]) {
    use wow_ui_sim::lua_api::state::LfgProposalEncounter;
    {
        let mut sim = env.state().borrow_mut();
        let row = sim
            .lfd_dungeons
            .iter_mut()
            .find(|row| row.name == name)
            .unwrap();
        row.dungeon_id = id;
        sim.lfg_proposal_encounters.insert(
            id,
            rows.iter()
                .map(|(name, killed)| LfgProposalEncounter {
                    name: (*name).into(),
                    killed: *killed,
                })
                .collect(),
        );
    }
}

prefork_full_ui_case! {
fn proposal_ara_kara_encounters(env: &WowLuaEnv) {
    dungeon(env, 2604, "Ara-Kara, City of Echoes", &[("Avanoxx", false), ("Anub'zekt", false), ("Ki'katal the Harvester", false)]);
}
}

prefork_full_ui_case! {
fn proposal_stonevault_encounters(env: &WowLuaEnv) {
    dungeon(env, 2693, "The Stonevault", &[("E.D.N.A.", true), ("Skarmorak", true), ("Master Machinists", false), ("Void Speaker Eirich", false)]);
}
}

fn guild(env: &WowLuaEnv, spell: u32, title: &str, description: &str) {
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .entry(spell)
        .or_default()
        .description = Some(description.into());
    replay(
        env,
        &format!("local spell,title,description={spell},{title:?},{description:?}"),
        GUILD,
    );
}

prefork_full_ui_case! {
fn guild_hasty_hearth_description(env: &WowLuaEnv) {
    guild(env, 83944, "Hasty Hearth", "Supplied Hasty Hearth description");
}
}

prefork_full_ui_case! {
fn guild_mobile_banking_description(env: &WowLuaEnv) {
    guild(env, 83958, "Mobile Banking", "Supplied Mobile Banking description");
}
}
