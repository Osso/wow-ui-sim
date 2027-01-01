use super::Aliases;

pub const ALIASES: Aliases = &[
    ("CanEditOfficerNote", "C_GuildInfo", "CanEditOfficerNote"),
    ("CanViewOfficerNote", "C_GuildInfo", "CanViewOfficerNote"),
    (
        "GetAutoCompletePresenceID",
        "C_AutoComplete",
        "GetAutoCompletePresenceID",
    ),
    ("GetIgnoreName", "C_FriendList", "GetIgnoreName"),
    ("GetNumIgnores", "C_FriendList", "GetNumIgnores"),
    ("GetNumWhoResults", "C_FriendList", "GetNumWhoResults"),
    ("GuildRoster", "C_GuildInfo", "GuildRoster"),
    ("PromoteToLeader", "C_PartyInfo", "PromoteToLeader"),
    ("SetGuildInfoText", "C_GuildInfo", "SetInfoText"),
    ("SetSelectedIgnore", "C_FriendList", "SetSelectedIgnore"),
];
