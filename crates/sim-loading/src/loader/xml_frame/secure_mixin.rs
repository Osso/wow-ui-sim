const SECURE_MIXIN_TRANSFORM: &str = r#"
    __secureMixinMethods = __secureMixinMethods or {}
    for _, name in ipairs(names) do
        local mv = _G[name] or (__secureenv and rawget(__secureenv, name))
        if mv and type(mv) == 'table' then
            local vv = {}
            for k, v in pairs(mv) do
                vv[k] = v
                mv[k] = nil
            end
            setmetatable(mv, { __index = vv, __metatable = 0 })
            __secureMixinMethods[mv] = vv
        end
    end
"#;

pub fn secure_mixin_names(secure_mixin_attr: &str) -> Vec<String> {
    secure_mixin_attr
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn secure_mixin_script(names: &[String]) -> String {
    let names_table = names
        .iter()
        .map(|name| format!("{name:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("local names = {{{names_table}}}\n{SECURE_MIXIN_TRANSFORM}")
}
