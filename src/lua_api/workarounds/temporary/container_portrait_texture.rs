//! Temporary bag portrait helper of the clients without the container API.

/// Retail/PTR/Forever publish the modeled `C_Container.SetBagPortraitTexture`
/// (`c_api::container_item_queries`); other profiles keep this Lua fallback.
const BAG_PORTRAIT_TEXTURE_LUA: &str = r#"
-- C_Container's metatable can expose generated method stubs through __index;
-- rawget keeps this workaround tied to the explicit table slot.
if C_Container ~= nil and type(rawget(C_Container, "SetBagPortraitTexture")) ~= "function" then
  function C_Container.SetBagPortraitTexture(texture, bagID)
    if texture == nil then
      return
    end
    -- INFERRED: the native call draws the backpack icon for container 0.
    if bagID == 0 then
      texture:SetTexture("Interface\\Buttons\\Button-Backpack-Up")
      return
    end
    local inventoryID = C_Container.ContainerIDToInventoryID(bagID)
    texture:SetTexture(inventoryID and GetInventoryItemTexture("player", inventoryID))
  end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !crate::c_api::item_spell::has_modern_container_queries() {
        lua.exec(BAG_PORTRAIT_TEXTURE_LUA)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    fn installs_bag_portrait_texture_helper_when_missing() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            rawset(C_Container, "SetBagPortraitTexture", nil)
            C_Container.ContainerIDToInventoryID = function()
              return 21
            end
            GetInventoryItemTexture = function()
              return "portrait_texture"
            end
            "#,
        )
        .expect("fixture should reset helper and inventory texture");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("container portrait helper should apply");
        }
        let helper_type: String = env
            .eval("return type(C_Container.SetBagPortraitTexture)")
            .expect("helper type probe should run");
        assert_eq!(helper_type, "function");

        let texture: String = env
            .eval(
                r#"
                local portrait = {
                  value = nil,
                  SetTexture = function(self, texture)
                    self.value = texture
                  end,
                }
                C_Container.SetBagPortraitTexture(portrait, Enum.BagIndex.Bag_1)
                return portrait.value
                "#,
            )
            .expect("bag portrait helper should run");

        assert_eq!(texture, "portrait_texture");
    }

    #[test]
    fn preserves_existing_bag_portrait_texture_helper() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_Container.SetBagPortraitTexture = function(texture)
              texture:SetTexture("custom")
            end
            "#,
        )
        .expect("fixture should install custom helper");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("container portrait helper should apply");
        }

        let texture: String = env
            .eval(
                r#"
                local frame = CreateFrame("Frame")
                local portrait = frame:CreateTexture(nil, "ARTWORK")
                C_Container.SetBagPortraitTexture(portrait, Enum.BagIndex.Bag_1)
                return portrait:GetTexture()
                "#,
            )
            .expect("custom bag portrait helper should run");

        assert_eq!(texture, "custom");
    }
}
