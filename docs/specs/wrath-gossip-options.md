# Wrath gossip options

Wrath is client 3.3.5a (build 12340, interface 30300). The readers use `GossipState`, the model of `C_GossipInfo`. Consumers: `FrameXML/GossipFrame.lua`, `UIParent.lua`, `StaticPopup.lua`.

## What it must do

- [ ] `GetGossipOptions` gives name and type for each option in list order. The type comes from the option's icon file ID in the community listfile; an unknown ID is `gossip`.
- [ ] `SelectGossipOption(position, code, confirmed)` records the selection of the option at that position.
- [ ] An option with a supplied confirmation sends `GOSSIP_CONFIRM` with position, text and cost until it is confirmed.
- [ ] `ForceGossip` is 1 or nil.

## Tests asserting this spec

`tests/wrath_gossip_options.rs`. Not run yet: the source was written without a build.
