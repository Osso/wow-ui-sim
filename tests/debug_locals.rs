//! `docs/specs/debuglocals.md`. Wrath keeps a Lua version with its own text.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
    function CheckText(want, got)
        assert(want == got, "want:\n" .. want .. "\ngot:\n" .. tostring(got))
    end
"#;

fn check(code: &str) {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(HELPERS).expect("helpers");
    env.exec(code).expect("debuglocals text");
}

#[test]
fn values_have_the_client_formats() {
    check(
        r#"
        local function probe()
            local none, yes, no = nil, true, false
            local whole, negative, half, large = 7, -3, 0.5, 1e300
            local infinite, negative_infinite, not_a_number = 1 / 0, -1 / 0, 0 / 0
            local quoted, lines = 'a "b" \\', "first\nsecond"
            local thread = coroutine.create(function() end)
            local text = debuglocals()
            return text
        end
        CheckText(table.concat({
            'none=nil', 'yes=true', 'no=false', 'whole=7', 'negative=-3', 'half=0.500000',
            'large=' .. string.format("%.6f", 1e300), 'infinite=Infinite',
            'negative_infinite=Infinite', 'not_a_number=NaN', 'quoted="a "b" \\"',
            'lines="first"', 'thread=<thread>', '',
        }, "\n"), probe())
        "#,
    );
}

#[test]
fn a_function_value_shows_where_it_was_defined() {
    check(
        r#"
        local source = "return function()\nlocal inner = function() end\n"
            .. "local native = string.format\nlocal text = debuglocals()\nreturn text\nend"
        CheckText(
            "inner=<function> defined @Locals.lua:2\nnative=<function> defined =[C]:-1\n",
            loadstring(source, "@Locals.lua")()())
        "#,
    );
}

#[test]
fn the_first_argument_switches_the_filter_and_the_second_is_not_read() {
    check(
        r#"
        local function probe(...)
            local callback, city = string.format, "Darnassus"
            local text = debuglocals(...)
            return text
        end
        local all = "callback=<function> defined =[C]:-1\ncity=\"Darnassus\"\n"
        local filtered = "city=\"Darnassus\"\n"
        CheckText(all, probe())
        CheckText(all, probe(nil, true))
        CheckText(all, probe(false))
        CheckText(filtered, probe(1))
        CheckText(filtered, probe(1, false))
        CheckText(filtered, probe(0))
        CheckText(filtered, probe("1"))
        "#,
    );
}

#[test]
fn a_level_selects_the_function_and_upvalues_follow_the_locals() {
    check(
        r#"
        local shared = 5
        local function inner(level)
            local own = "inner"
            local text = debuglocals(level)
            return text
        end
        local function outer(level)
            local own = "outer" .. shared
            local text = inner(level)
            return text
        end
        CheckText('level=1\nown="inner"\n', outer(1))
        local text = outer(2)
        assert(text:find('^level=2\nown="outer5"\nshared=5\n'), text)
        CheckText("", outer(50))
        "#,
    );
}

#[test]
fn a_table_shows_one_level_of_entries() {
    check(
        r#"
        local function probe(value, ...)
            local text = debuglocals(...)
            return text
        end
        CheckText("value=<table>\n", probe({}))
        CheckText("value=<table>\n", probe({ print }, 1))
        CheckText("value=<table>{\n 1=10\n 2=<table>\n 3=\"x\"\n}\n", probe({ 10, { 1 }, "x" }))
        CheckText("value=<table>{\n key=true\n}\n", probe({ key = true }))
        CheckText("value=<table>{\n 0.500000=1\n}\n", probe({ [0.5] = 1 }))
        CheckText("value=<table>{\n boolean=1\n}\n", probe({ [true] = 1 }))
        CheckText("value=<table>{\n table=1\n}\n", probe({ [{}] = 1 }))
        CheckText("value=<table>{\n function=1\n}\n", probe({ [print] = 1 }, 1))
        "#,
    );
}

#[test]
fn a_frame_shows_its_name_and_source() {
    check(
        r#"
        local frame = CreateFrame("Frame", "LocalsFrame", UIParent)
        frame.city = "Darnassus"
        local function probe(value)
            local text = debuglocals(1)
            return text
        end
        local text = probe(frame)
        assert(text:find("^value=LocalsFrame <[^\n]*>{\n"), text)
        assert(text:find('\n city="Darnassus"\n', 1, true), text)
        text = probe({ frame })
        assert(text:find("^value=<table>{\n 1=LocalsFrame <[^\n]*>\n}\n$"), text)
        "#,
    );
}

#[test]
fn to_debug_string_replaces_the_table_text() {
    check(
        r#"
        local function probe(value)
            local text = debuglocals(1)
            return text
        end
        local function named(result)
            return { ToDebugString = function(self) return result or self.name end }
        end
        CheckText("value=City\n", probe(named("City")))
        CheckText("value=\n", probe(named(12)))
        local object = named()
        object.name = "Darnassus"
        CheckText('value=Darnassus{\n name="Darnassus"\n}\n', probe(object))
        CheckText("value=<table>{\n 1=City\n}\n", probe({ named("City") }))
        "#,
    );
}

#[test]
fn an_error_in_to_debug_string_is_reported_or_raised() {
    let raises = cfg!(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ));
    check(&format!(
        r#"
        local raises, reports = {raises}, 0
        seterrorhandler(function() reports = reports + 1 end)
        local function probe(value)
            local text = debuglocals(1)
            return text
        end
        local ok, text = pcall(probe, {{ ToDebugString = function() error("no text") end }})
        if raises then
            assert(not ok and text:find("no text", 1, true) and reports == 0, tostring(text))
        else
            assert(ok and reports == 1, tostring(text))
            CheckText("value=\n", text)
        end
        "#
    ));
}

#[test]
fn the_result_is_cut_at_4095_characters() {
    check(
        r#"
        local function probe(value, last)
            local text = debuglocals()
            return text
        end
        CheckText('value="' .. ("x"):rep(4088), probe(("x"):rep(5000), 1))
        local list = {}
        for index = 1, 5000 do list[index] = index end
        assert(#probe(list) == 4095)
        "#,
    );
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn secret_values_show_their_text_only_with_access() {
    check(
        r#"
        local function readable(value)
            local text = debuglocals(1)
            return text
        end
        local function unreadable(value)
            dropsecretaccess()
            local text = debuglocals(1)
            return text
        end
        CheckText('value=<secret>"x"\n', readable(secretwrap("x")))
        CheckText("value=<secret string>\n", unreadable(secretwrap("x")))
        CheckText("value=<secret number>\n", unreadable(secretwrap(4)))
        CheckText("value=<secret table>\n", unreadable(secretwrap({ 1 })))
        "#,
    );
}
