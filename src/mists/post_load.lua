-- Mists post-load workarounds that need to wrap functions defined by
-- FrameXML / Blizzard_* addons.

-- The community listfile has no GuildCommunities micro button art, so the vendor
-- texture names resolve to nothing. Retire this when the listfile names them.
if type(LoadMicroButtonTextures) == "function"
   and rawget(_G, "__wow_sim_mists_micro_button_textures_wrapped") ~= true then
  local original = LoadMicroButtonTextures
  local aliases = {
    GuildCommunities = "Socials",
    ["GuildCommunities-GuildColor"] = "Socials",
  }

  function LoadMicroButtonTextures(button, name, ...)
    return original(button, aliases[name] or name, ...)
  end

  if GuildMicroButton then
    LoadMicroButtonTextures(GuildMicroButton, "GuildCommunities")
  end

  rawset(_G, "__wow_sim_mists_micro_button_textures_wrapped", true)
end
