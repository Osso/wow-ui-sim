//! Per-member search result rows: `C_LFGList.GetSearchResultLeaderInfo` and
//! `GetSearchResultPlayerInfo` (Forever 70707 `LFGListInfoDocumentation.lua:411-443`)
//! publish `LfgSearchResultPlayerInfo` (`:1017-1031`) from the members of the listing.
//! `A_Admin.SetPremadeListingMembers(searchResultID, members)` replaces them.

use crate::c_api::c_lfg_list_roles::LfgRoles;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LfgSearchMember {
    pub name: Option<String>,
    pub level: Option<f64>,
    pub area_name: Option<String>,
    pub class_name: String,
    pub class_filename: String,
    pub spec_name: Option<String>,
    pub assigned_role: String,
    pub lfg_roles: LfgRoles,
    pub is_leader: bool,
    pub is_leaver: bool,
}

impl LfgSearchMember {
    /// An invented member of an example listing. Each client and faction has these classes, and
    /// each client has these specializations.
    pub(crate) fn example(role: &str, place: usize) -> Self {
        let choices: &[(i32, &str)] = match role {
            "TANK" => &[(1, "Protection")],
            "HEALER" => &[(5, "Holy"), (11, "Restoration")],
            _ => &[
                (8, "Frost"),
                (4, "Assassination"),
                (3, "Marksmanship"),
                (9, "Destruction"),
            ],
        };
        let (class_index, spec_name) = choices[place % choices.len()];
        let (class_name, class_filename, _) =
            crate::lua_api::game_data::class_info_by_index(class_index);
        Self {
            level: Some(f64::from(crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL)),
            class_name: class_name.into(),
            class_filename: class_filename.into(),
            spec_name: Some(spec_name.into()),
            assigned_role: role.into(),
            lfg_roles: LfgRoles {
                tank: role == "TANK",
                healer: role == "HEALER",
                dps: role == "DAMAGER",
            },
            ..Self::default()
        }
    }
}
