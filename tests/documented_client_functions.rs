//! Documented client functions that need only the state of the simulator.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::game_data::RACE_DATA;

fn run(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn a_measured_call_gives_its_results_and_then_the_measurement() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local function work(first, second, third)
            C_AddOnProfiler.AddMeasuredCallEvent("start")
            local kept = {}
            for index = 1, 1000 do kept[index] = { index } end
            C_AddOnProfiler.AddMeasuredCallEvent("end")
            Kept = kept
            return third, second, first
        end
        local a, b, c, measured = C_AddOnProfiler.MeasureCall(work, 1, nil, 3)
        assert(a == 3 and b == nil and c == 1)
        assert(measured.elapsedMilliseconds > 0)
        assert(math.abs(measured.elapsedTicks / C_AddOnProfiler.GetTicksPerSecond() * 1000
            - measured.elapsedMilliseconds) < 0.001)
        assert(#measured.events == 2)
        assert(measured.events[1].name == "start" and measured.events[2].name == "end")
        assert(measured.events[2].elapsedTicks >= measured.events[1].elapsedTicks)
        C_AddOnProfiler.AddMeasuredCallEvent("outside")
        assert(#measured.events == 2)
    "#,
    );
}

#[test]
fn an_error_in_a_measured_call_goes_to_the_caller() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local ok, message = pcall(C_AddOnProfiler.MeasureCall, function() error("broken", 0) end)
        assert(not ok and message == "broken", message)
        local measured = C_AddOnProfiler.MeasureCall(function() end)
        assert(#measured.events == 0)
    "#,
    );
}

fn select_race(env: &WowLuaEnv, file_name: &str, sex: i32) {
    let race = RACE_DATA.iter().position(|race| race.1 == file_name);
    let mut sim = env.state().borrow_mut();
    sim.player.race_index = race.expect("race");
    sim.player.sex = sex;
}

#[test]
fn the_character_data_is_the_race_of_the_player() {
    let env = WowLuaEnv::new().expect("create environment");
    select_race(&env, "Human", 3);
    run(
        &env,
        r#"
        local data = C_PlayerInfo.GetPlayerCharacterData()
        assert(data.name == "Human" and data.fileName == "Human", data.name)
        assert(data.createScreenIconAtlas == "charactercreate-humans" and data.sex == 1)
        assert(data.alternateFormRaceData == nil)
    "#,
    );
    select_race(&env, "Worgen", 2);
    run(
        &env,
        r#"
        local data = C_PlayerInfo.GetPlayerCharacterData()
        assert(data.fileName == "Worgen" and data.sex == 0)
        local form = data.alternateFormRaceData
        assert(form.raceID == 23 and form.fileName == "Human", form.raceID)
        assert(form.createScreenIconAtlas == "charactercreate-humans")
    "#,
    );
}

#[test]
fn a_tower_layer_gives_the_text_of_its_row_lock() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, "assert(IsJailersTowerLayerTimeLocked(8) == nil)");
    env.state().borrow_mut().torghast.third_row_locked = true;
    run(
        &env,
        r#"
        assert(IsJailersTowerLayerTimeLocked(6) == nil)
        assert(IsJailersTowerLayerTimeLocked(7) == JAILERS_TOWER_LAYER_PICKER_THIRD_ROW_LOCKED)
        assert(IsJailersTowerLayerTimeLocked(7) ~= nil)
    "#,
    );
}

#[test]
fn a_graphics_restart_sends_its_event_after_the_call() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("GX_RESTARTED")
        frame:SetScript("OnEvent", function() Restarted = true end)
        RestartGx()
        assert(not Restarted)
    "#,
    );
    env.process_timers().expect("timers");
    run(&env, "assert(Restarted)");
}

#[test]
fn fixed_answers_of_the_english_client() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(DoesCurrentLocaleSellExpansionLevels() == true)
        assert(C_LegendaryCrafting.GetRuneforgeLegendaryCraftSpellID() == 288097)
        assert(IsMovieReadable(-1) == false)
    "#,
    );
}

/// `Sent` gets each named event with its arguments.
const LISTENER: &str = r#"
    Sent = {}
    function listen(...)
        local frame = CreateFrame("Frame")
        for _, event in ipairs({...}) do frame:RegisterEvent(event) end
        frame:SetScript("OnEvent", function(_, ...) table.insert(Sent, {...}) end)
    end
"#;

#[test]
fn a_rated_queue_needs_a_role() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("UI_ERROR_MESSAGE", "UPDATE_BATTLEFIELD_STATUS")
        SetPVPRoles(false, false, false)
        C_PvP.JoinRatedBGBlitz()
        C_PvP.JoinBrawl()
        assert(#Sent == 2)
        for _, sent in ipairs(Sent) do
            assert(sent[1] == "UI_ERROR_MESSAGE" and sent[3] == ERR_LFG_NO_ROLES_SELECTED)
        end
        assert(GetBattlefieldStatus(1) == "none")
        SetPVPRoles(false, false, true)
        C_PvP.JoinRatedBGBlitz()
        local status, name = GetBattlefieldStatus(1)
        assert(status == "queued" and name == PVP_RATED_BG_BLITZ, tostring(name))
    "#,
    );
}

#[test]
fn a_web_texture_is_refused_and_keeps_its_picture() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("URL_TEXTURE_REQUEST_RESULT")
        local texture = UIParent:CreateTexture()
        texture:SetTexture("Interface\\Buttons\\WHITE8X8")
        local before = texture:GetTexture()
        C_Texture.SetURLTexture(texture, "https://example.invalid/picture.png")
        assert(#Sent == 1 and Sent[1][2] == texture)
        assert(Sent[1][3] == Enum.UrlTextureResult.NotAllowed)
        assert(texture:GetTexture() == before)
        assert(not pcall(C_Texture.SetURLTexture, UIParent, "https://example.invalid"))
        assert(not pcall(C_ReportSystem.SetScreenshotPreviewTexture, UIParent))
        C_ReportSystem.SetScreenshotPreviewTexture(texture)
        assert(texture:GetTexture() == before)
    "#,
    );
}

#[test]
fn a_known_player_can_get_a_whisper() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("CAN_LOCAL_WHISPER_TARGET_RESPONSE")
        Known = UnitGUID("player")
        C_ChatInfo.RequestCanLocalWhisperTarget(Known)
        C_ChatInfo.RequestCanLocalWhisperTarget("Player-1-0BADF00D")
        assert(#Sent == 0)
    "#,
    );
    env.process_timers().expect("timers");
    run(
        &env,
        r#"
        assert(#Sent == 2)
        assert(Sent[1][2] == Known and Sent[1][3] == Enum.ChatWhisperTargetStatus.CanWhisper)
        assert(Sent[2][2] == "Player-1-0BADF00D")
        assert(Sent[2][3] == Enum.ChatWhisperTargetStatus.Offline)
    "#,
    );
}

#[test]
fn a_decor_refund_removes_the_rows() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("BULK_REFUND_RESULT_RECEIVED", "CATALOG_SHOP_REFUNDABLE_DECORS_UPDATED")
        A_Admin.SetCatalogShopObservations([[{"refundableDecors":[
            {"productId":1,"decorGuid":"Housing-1","timeRemainingSeconds":60,"name":"Chair","price":"5"},
            {"productId":2,"decorGuid":"Housing-2","timeRemainingSeconds":90,"name":"Table","price":"9"}]}]])
        C_CatalogShop.BulkRefundDecors({})
        assert(#Sent == 1 and Sent[1][2] == Enum.BulkRefundResult.ResultInvalidRequest)
        C_CatalogShop.BulkRefundDecors({"Housing-1", "Housing-3"})
        C_CatalogShop.BulkRefundDecors({"Housing-1"})
        C_CatalogShop.RefreshRefundableDecors()
        assert(#Sent == 1)
        local rows = C_CatalogShop.GetRefundableDecors()
        assert(#rows == 1 and rows[1].decorGUID == "Housing-2")
    "#,
    );
    env.process_timers().expect("timers");
    run(
        &env,
        r#"
        assert(#Sent == 4)
        assert(Sent[2][2] == Enum.BulkRefundResult.ResultInvalidRequest)
        assert(Sent[3][2] == Enum.BulkRefundResult.ResultOk)
        assert(Sent[4][1] == "CATALOG_SHOP_REFUNDABLE_DECORS_UPDATED" and #Sent[4] == 1)
    "#,
    );
}

#[test]
fn a_housing_currency_purchase_asks_for_its_confirmation() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, LISTENER);
    run(
        &env,
        r#"
        listen("SECURE_TRANSFER_HOUSING_CURRENCY_PURCHASE_CONFIRMATION")
        C_CatalogShop.StartHousingVCPurchaseConfirmation(77)
        assert(#Sent == 1 and #Sent[1] == 1)
        assert(C_SecureTransfer.GetHousingVCPurchaseProductID() == 77)
    "#,
    );
}

#[test]
fn the_teleport_out_needs_a_completed_delve() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        A_Admin.SetGroupActivityState('{"delveInProgress":true}')
        C_PartyInfo.DelveTeleportOut()
        assert(C_PartyInfo.IsDelveInProgress())
        A_Admin.SetGroupActivityState('{"delveInProgress":true,"delveComplete":true}')
        C_PartyInfo.DelveTeleportOut()
        assert(not C_PartyInfo.IsDelveInProgress() and not C_PartyInfo.IsDelveComplete())
    "#,
    );
}

#[test]
fn requests_that_the_simulated_server_never_refuses_or_answers() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(C_Spell.IsSpellDisabled(133) == false)
        assert(C_PvP.StartSoloRBGWarGameByName("Somebody") == 0)
        assert(C_PvP.StartSpectatorSoloRBGWarGame(1, 2, "", false) == 0)
        assert(select('#', C_VoiceChat.SpeakRemoteTextSample("Sample")) == 0)
    "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn a_skill_line_ability_names_its_recipe() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(C_TradeSkillUI.GetRecipeInfoForSkillLineAbility(46625).recipeID == 365729)
        assert(C_TradeSkillUI.GetRecipeInfoForSkillLineAbility(-1) == nil)
    "#,
    );
}
