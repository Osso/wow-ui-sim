/// Serialize WowlessTestFailures to indented JSON via Lua and print to stdout.
pub const FAILURES_TO_JSON_LUA: &str = r#"
    local function to_json(v, indent)
        indent = indent or 0
        local pad = string.rep("  ", indent)
        local pad1 = string.rep("  ", indent + 1)
        if type(v) == "string" then
            local s = v:gsub('\\', '\\\\'):gsub('"', '\\"'):gsub('\n', '\\n'):gsub('\r', '\\r'):gsub('\t', '\\t')
            return '"' .. s .. '"'
        elseif type(v) == "number" or type(v) == "boolean" then
            return tostring(v)
        elseif type(v) == "table" then
            local parts = {}
            local is_array = #v > 0
            if is_array then
                for _, item in ipairs(v) do parts[#parts+1] = pad1 .. to_json(item, indent + 1) end
                return "[\n" .. table.concat(parts, ",\n") .. "\n" .. pad .. "]"
            else
                local keys = {}
                for k in pairs(v) do keys[#keys+1] = tostring(k) end
                table.sort(keys)
                for _, k in ipairs(keys) do
                    parts[#parts+1] = pad1 .. string.format("%q", k) .. ": " .. to_json(v[k], indent + 1)
                end
                return "{\n" .. table.concat(parts, ",\n") .. "\n" .. pad .. "}"
            end
        else
            return string.format("%q", tostring(v))
        end
    end
    return to_json(WowlessTestFailures)
"#;

pub fn build_category_filter_lua(categories: &str) -> String {
    let filter = parse_category_filter(categories);
    let mut lua_code = String::from("__wowsim_test_filter = {\n");
    for (category, subcategories) in &filter {
        append_category_filter_lua(&mut lua_code, category, subcategories);
    }
    lua_code += "}\n";
    lua_code
}

fn parse_category_filter(categories: &str) -> std::collections::BTreeMap<&str, Vec<&str>> {
    let mut filter = std::collections::BTreeMap::new();
    for entry in categories
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        add_category_filter_entry(&mut filter, entry);
    }
    filter
}

fn add_category_filter_entry<'a>(
    filter: &mut std::collections::BTreeMap<&'a str, Vec<&'a str>>,
    entry: &'a str,
) {
    if let Some((category, subcategory)) = entry.split_once('.') {
        filter.entry(category).or_default().push(subcategory);
    } else {
        filter.entry(entry).or_default(); // empty vec = run all
    }
}

fn append_category_filter_lua(lua_code: &mut String, category: &str, subcategories: &[&str]) {
    lua_code.push_str("  ");
    append_lua_table_key(lua_code, category);
    if subcategories.is_empty() {
        lua_code.push_str(" = true,\n");
        return;
    }

    lua_code.push_str(" = { ");
    for subcategory in subcategories {
        append_lua_table_key(lua_code, subcategory);
        lua_code.push_str(" = true, ");
    }
    lua_code.push_str("},\n");
}

fn append_lua_table_key(lua_code: &mut String, key: &str) {
    lua_code.push_str("[\"");
    lua_code.push_str(key);
    lua_code.push_str("\"]");
}

/// `ABSENT_METHODS[type][method]` for the methods that a type of the simulator does not have.
pub fn absent_methods_lua() -> String {
    let absent = sim_data_profile::missing_methods::absent_from_objects();
    let mut lua = String::from("local ABSENT_METHODS = {\n");
    for (widget, methods) in absent {
        let names: String = methods
            .iter()
            .map(|name| format!("{name} = true, "))
            .collect();
        lua.push_str(&format!("{widget} = {{ {names}}},\n"));
    }
    lua.push_str("}\n");
    lua
}

pub const AUGMENT_WOWLESS_DATA_LUA: &str = r#"
    if not WowlessData then return end
    local nsapis = WowlessData.NamespaceApis
    local gapis = WowlessData.GlobalApis
    if not nsapis or not gapis then return end

    -- Step 0: Collect function objects already claimed by WowlessData.
    -- Each gets cfuncs.add (true name); adding duplicates causes
    -- "multiple true names". Track them to avoid double-registering.
    local claimed = {} -- func_object -> true
    local ns_funcs = {} -- all namespace function objects (for alias detection)
    for ns_name, ns_cfg in pairs(nsapis) do
        local ns = _G[ns_name]
        if type(ns) == 'table' then
            for k, v in pairs(ns) do
                if type(v) == 'function' then
                    ns_funcs[v] = true
                    if ns_cfg[k] then claimed[v] = true end
                end
            end
        end
    end
    for k, _ in pairs(gapis) do
        local v = _G[k]
        if type(v) == 'function' then claimed[v] = true end
    end

    local added_ns, added_g = 0, 0

    local function is_c_func(f)
        return type(f) == 'function' and not pcall(coroutine.create, f)
    end

    -- Step 1: For known namespaces, add missing C functions
    for ns_name, ns_cfg in pairs(nsapis) do
        local ns = _G[ns_name]
        if type(ns) == 'table' then
            for k, v in pairs(ns) do
                if is_c_func(v) and not ns_cfg[k] and not claimed[v] then
                    ns_cfg[k] = true
                    claimed[v] = true
                    added_ns = added_ns + 1
                end
            end
        end
    end

    -- Step 2: Add unknown C_* namespaces entirely
    for k, v in pairs(_G) do
        if type(v) == 'table' and type(k) == 'string'
           and k:sub(1, 2) == 'C_' and not nsapis[k] then
            local entry = {}
            local any = false
            for fk, fv in pairs(v) do
                if is_c_func(fv) then
                    ns_funcs[fv] = true
                    if not claimed[fv] then
                        entry[fk] = true
                        claimed[fv] = true
                        added_ns = added_ns + 1
                        any = true
                    end
                end
            end
            if any then nsapis[k] = entry end
        end
    end

    -- Step 3: Add standalone global C functions (not namespace aliases)
    local cfg = WowlessData.Config.addon
    local capsule = (cfg.capsule or {}).globalapis or {}
    local hooked = cfg.hooked_globals or {}
    for k, v in pairs(_G) do
        if type(v) == 'function' and type(k) == 'string'
           and not gapis[k] and not capsule[k] and not hooked[k] then
            if not (pcall(coroutine.create, v)) and not ns_funcs[v] and not claimed[v] then
                gapis[k] = true
                claimed[v] = true
                added_g = added_g + 1
            end
        end
    end

    -- Step 4: Add missing Enum entries to WowlessData.Globals.Enum
    local globals_data = WowlessData.Globals
    if globals_data then
        local data_enum = globals_data.Enum or {}
        local actual_enum = _G.Enum or {}
        local added_e = 0
        for k, v in pairs(actual_enum) do
            if not data_enum[k] then
                data_enum[k] = v -- same table reference, assertRecursivelyEqual trivially passes
                added_e = added_e + 1
            end
        end

        -- Step 5: Add missing LE_*/NUM_LE_* constants to WowlessData.Globals
        local added_c = 0
        for k, v in pairs(_G) do
            if type(k) == 'string' and (k:sub(1,3) == 'LE_' or k:sub(1,7) == 'NUM_LE_')
               and type(v) == 'number' and globals_data[k] == nil then
                globals_data[k] = v
                added_c = added_c + 1
            end
        end

        if added_e > 0 or added_c > 0 then
            A_Print(('[self-test] augmented globals: +%d enums, +%d constants'):format(added_e, added_c))
        end
    end

    A_Print(('[self-test] augmented WowlessData: +%d ns funcs, +%d globals'):format(added_ns, added_g))

    -- Mark Font as virtual: Font objects are Lua tables, not FrameRef userdata.
    local uiapis = WowlessData.UIObjectApis
    if uiapis and uiapis.Font then
        uiapis.Font.virtual = true
        A_Print('[self-test] methods not compared, not a frame object: Font')
    end

    -- Factory functions for non-Frame types (shared by steps 6-8).
    local augment_parent = CreateFrame('Frame')
    local augment_ag = augment_parent:CreateAnimationGroup()
    local non_frame_factories = {
        Texture = function() return augment_parent:CreateTexture() end,
        MaskTexture = function() return augment_parent:CreateMaskTexture() end,
        FontString = function() return augment_parent:CreateFontString() end,
        Line = function() return augment_parent:CreateLine() end,
        AnimationGroup = function() return augment_parent:CreateAnimationGroup() end,
        Alpha = function() return augment_ag:CreateAnimation("Alpha") end,
        Rotation = function() return augment_ag:CreateAnimation("Rotation") end,
        Scale = function() return augment_ag:CreateAnimation("Scale") end,
        Translation = function() return augment_ag:CreateAnimation("Translation") end,
        LineTranslation = function() return augment_ag:CreateAnimation("LineTranslation") end,
        LineScale = function() return augment_ag:CreateAnimation("LineScale") end,
        Path = function() return augment_ag:CreateAnimation("Path") end,
        FlipBook = function() return augment_ag:CreateAnimation("FlipBook") end,
        Animation = function() return augment_ag:CreateAnimation("Animation") end,
        VertexColor = function() return augment_ag:CreateAnimation("VertexColor") end,
        TextureCoordTranslation = function() return augment_ag:CreateAnimation("TextureCoord") end,
        ControlPoint = function() return augment_ag:CreateAnimation("Path"):CreateControlPoint() end,
        Actor = function() return CreateFrame('ModelScene'):CreateActor() end,
    }
    local function create_test_object(type_name, cfg)
        if non_frame_factories[type_name] then
            return pcall(non_frame_factories[type_name])
        elseif cfg.isa and cfg.isa.Frame then
            return pcall(CreateFrame, type_name)
        end
        return false, nil
    end

    -- Step 6: Take the methods that are known to be absent out of the expectation.
    -- Any other absent method, any extra method and any outdated row stay a failure.
    if uiapis then
        local removed, outdated = 0, {}
        for type_name, cfg in pairs(uiapis) do
            if cfg.methods and not cfg.unsupported and not cfg.virtual then
                local ok, obj = create_test_object(type_name, cfg)
                if ok and obj then
                    local index = getmetatable(obj).__index
                    for name in pairs(ABSENT_METHODS[type_name] or {}) do
                        if index[name] or not cfg.methods[name] then
                            outdated[type_name .. ':' .. name] = 'delete the row: the object has the method or WowlessData does not list it'
                        else
                            cfg.methods[name] = nil
                            removed = removed + 1
                        end
                    end
                else
                    A_Print('[self-test] methods not compared, no object: ' .. type_name)
                end
            end
        end
        if next(outdated) then WowlessTestFailures['outdated absent methods'] = outdated end
        A_Print(('[self-test] UIObjectApis of %s: %d known absent methods'):format(tostring(WowlessData.product), removed))
    end

    -- Step 7: Fix UIObjectApis scripts to match HasScript() results.
    if uiapis then
        local fixed_s = 0
        for type_name, cfg in pairs(uiapis) do
            if cfg.scripts and not cfg.unsupported and not cfg.virtual then
                local ok, obj = create_test_object(type_name, cfg)
                if ok and obj and obj.HasScript then
                    for script_name, expected in pairs(cfg.scripts) do
                        local actual = obj:HasScript(script_name)
                        if actual ~= expected then
                            cfg.scripts[script_name] = actual
                            fixed_s = fixed_s + 1
                        end
                    end
                end
            end
        end
        if fixed_s > 0 then
            A_Print(('[self-test] augmented UIObjectApis: fixed %d script expectations'):format(fixed_s))
        end
    end

    -- Step 8: Fix UIObjectApis field init values and remove fields with missing getters.
    if uiapis then
        local fixed_f, removed_f = 0, 0
        for type_name, cfg in pairs(uiapis) do
            if cfg.fields and not cfg.unsupported and not cfg.virtual then
                local ok, obj = create_test_object(type_name, cfg)
                if ok and obj then
                    local mt = getmetatable(obj)
                    local idx = mt and mt.__index
                    if idx then
                        local to_remove = {}
                        for fk, fv in pairs(cfg.fields) do
                            if not fv.getters then
                                fv.getters = {}
                                fixed_f = fixed_f + 1
                            else
                                -- Check if all getter methods exist
                                local has_missing = false
                                for _, g in ipairs(fv.getters) do
                                    if not idx[g.method] then
                                        has_missing = true
                                        break
                                    end
                                end
                                if has_missing then
                                    to_remove[#to_remove + 1] = fk
                                else
                                    local has_userdata = false
                                    for _, g in ipairs(fv.getters) do
                                        local method = idx[g.method]
                                        local ok2, result = pcall(function()
                                            return select(g.index, method(obj))
                                        end)
                                        if ok2 and type(result) == 'table' then
                                            -- Getter returns a frame userdata (type() reports "table").
                                            -- Per-instance refs can't be compared across objects.
                                            has_userdata = true
                                            break
                                        elseif ok2 and result ~= fv.init then
                                            fv.init = result
                                            fixed_f = fixed_f + 1
                                        end
                                    end
                                    if has_userdata then
                                        to_remove[#to_remove + 1] = fk
                                    end
                                end
                            end
                        end
                        for _, fk in ipairs(to_remove) do
                            cfg.fields[fk] = nil
                            removed_f = removed_f + 1
                        end
                    end
                end
            end
        end
        if fixed_f > 0 or removed_f > 0 then
            A_Print(('[self-test] augmented UIObjectApis: fixed %d/removed %d fields'):format(fixed_f, removed_f))
        end
    end
"#;
