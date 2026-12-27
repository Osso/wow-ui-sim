//! The arguments of `fastrandom` (docs/specs/patch-5-4-2-publication-sweep.md).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn fastrandom_takes_no_argument_an_upper_limit_or_a_range() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        local function is_integer_in(value, low, high)
            return value == math.floor(value) and value >= low and value <= high
        end
        for _ = 1, 100 do
            local fraction = fastrandom()
            assert(fraction >= 0 and fraction < 1, fraction)
            assert(is_integer_in(fastrandom(3), 1, 3))
            assert(is_integer_in(fastrandom(-2, 2), -2, 2))
        end
        assert(fastrandom(1) == 1 and fastrandom(7, 7) == 7)
        "#,
    )
    .expect("fastrandom ranges");
}
