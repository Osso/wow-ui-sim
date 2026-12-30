//! Region templates of `CreateTexture`, `CreateMaskTexture`, `CreateLine`, `CreateVectorGraphics`
//! and `CreateFontString`.
//! The body of the XML load runs inside the call (clean-room answer 477, Q3).

use super::stack_taint::with_loader_source;
use super::xml_fontstring::{fontstring_body_code, resolve_fontstring_text};
use super::xml_layer_batch::{warn_font_string_templates, warn_missing_texture_template};
use super::xml_lua_args::XmlLuaArgs;
use super::xml_texture::texture_body_code;
use super::xml_vector_graphics::region_content;
use crate::lua_api::LoaderEnv;
use crate::lua_api::globals::create_frame::{
    declaration_source, expand_parent_name, has_named_font_global,
};
use crate::lua_api::methods::{borrow_lua, borrow_state, state_handle};
use crate::widget::WidgetType;
use crate::xml::TextureXml;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

#[derive(Clone, Copy, PartialEq)]
enum RegionKind {
    Texture,
    Mask,
    Line,
    /// Its factory refuses an unknown template name before the load.
    VectorGraphics,
}

fn region_kind(state: &LuaState, region_id: u64) -> LuaResult<RegionKind> {
    let sim = borrow_state(state)?;
    let Some(region) = sim.widgets.get(region_id) else {
        return Ok(RegionKind::Texture);
    };
    Ok(if region.is_mask {
        RegionKind::Mask
    } else if region.widget_type == WidgetType::Line {
        RegionKind::Line
    } else if region.object_type_name.as_deref() == Some("VectorGraphics") {
        RegionKind::VectorGraphics
    } else {
        RegionKind::Texture
    })
}

/// Load the texture template `name` into a new Texture, MaskTexture, Line or VectorGraphics.
pub(crate) fn apply_texture_template(
    state: &mut LuaState,
    parent_id: u64,
    region_id: u64,
    name: &str,
) -> LuaResult<()> {
    let kind = region_kind(state, region_id)?;
    let element = TextureXml {
        inherits: Some(name.to_string()),
        ..Default::default()
    };
    let source = crate::xml::get_texture_template(name).and_then(|own| own.declaration_taint);
    let region = NewRegion {
        parent_id,
        region_id,
        variable: "tex",
    };
    run_region_body(state, region, source.as_deref(), |env, parent, args| {
        if kind == RegionKind::Texture {
            warn_missing_texture_template(env, &element);
        }
        let texture = if kind == RegionKind::VectorGraphics {
            region_content(&element)
        } else {
            crate::xml::resolve_texture_inheritance(&element)
        };
        let (is_mask, is_line) = (kind == RegionKind::Mask, kind == RegionKind::Line);
        texture_body_code(&texture, parent, is_mask, is_line, args)
    })
}

/// Load the font string template `name` into a new FontString.
pub(crate) fn apply_font_string_template(
    state: &mut LuaState,
    parent_id: u64,
    region_id: u64,
    name: &str,
) -> LuaResult<()> {
    let resolved = crate::xml::resolve_font_string_template(name, &mut |font| {
        has_named_font_global(state, font)
    });
    let source = crate::xml::get_font_string_template(name).and_then(|own| own.declaration_taint);
    let region = NewRegion {
        parent_id,
        region_id,
        variable: "fs",
    };
    run_region_body(state, region, source.as_deref(), |env, parent, args| {
        warn_font_string_templates(env, &resolved);
        let text = resolve_fontstring_text(env, resolved.element.text.as_deref());
        fontstring_body_code(&resolved, parent, &text, args)
    })
}

struct NewRegion {
    parent_id: u64,
    region_id: u64,
    /// The name of the region in the generated code.
    variable: &'static str,
}

/// Run the code of `body` under the source of the template, as for a frame template. `body` gets
/// the name that `$parent` stands for.
fn run_region_body(
    state: &mut LuaState,
    region: NewRegion,
    declaration_taint: Option<&str>,
    body: impl FnOnce(&LoaderEnv<'_>, &str, &mut XmlLuaArgs) -> String,
) -> LuaResult<()> {
    let source = declaration_source(state, declaration_taint, false)?;
    let parent_name =
        expand_parent_name(&*borrow_state(state)?, Some(region.parent_id), "$parent").into_owned();
    let env = LoaderEnv::from_parts_active(borrow_lua(state)?, state_handle(state)?, state);
    let mut args = XmlLuaArgs::default();
    let parent = args.bind_frame_id(region.parent_id);
    let handle = args.bind_frame_id(region.region_id);
    let body = body(&env, &parent_name, &mut args);
    let variable = region.variable;
    let code = format!("local parent = {parent}\nlocal {variable} = {handle}\n{body}");
    with_loader_source(&env, source.as_deref(), || {
        env.exec_with_args(&code, &args.values)
    })
    .map_err(|error| runtime_error(error.to_string()))
}
