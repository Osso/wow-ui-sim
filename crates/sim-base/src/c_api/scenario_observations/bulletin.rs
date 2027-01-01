/// `Enum.ResidentType`.
pub const RESIDENT_PLAIN: i32 = 0;
pub const RESIDENT_MANAGER: i32 = 1;
pub const RESIDENT_OWNER: i32 = 2;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Bulletin {
    pub info: Neighborhood,
    pub texture_suffix: String,
    pub members: Vec<Member>,
}

impl Bulletin {
    pub fn member(&mut self, player: &str) -> Option<&mut Member> {
        self.members
            .iter_mut()
            .find(|member| member.player_guid == player)
    }

    pub fn transfer_to(&mut self, player: &str) -> Option<Vec<String>> {
        let name = self.member(player)?.resident_name.clone();
        let mut previous = Vec::new();
        for member in &mut self.members {
            if member.player_guid == player {
                member.resident_type = RESIDENT_OWNER;
            } else if member.resident_type == RESIDENT_OWNER {
                member.resident_type = RESIDENT_MANAGER;
                previous.push(member.player_guid.clone());
            }
        }
        self.info.owner_guid = player.to_string();
        self.info.owner_name = Some(name);
        Some(previous)
    }
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Neighborhood {
    pub neighborhood_type: i32,
    pub neighborhood_owner_type: i32,
    pub neighborhood_name: String,
    #[serde(rename = "neighborhoodGUID")]
    pub neighborhood_guid: String,
    #[serde(rename = "ownerGUID")]
    pub owner_guid: String,
    pub suggestion_reason: Option<i32>,
    pub owner_name: Option<String>,
    pub location_name: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Member {
    #[serde(rename = "playerGUID")]
    pub player_guid: String,
    pub resident_name: String,
    pub resident_type: i32,
    pub is_online: bool,
    #[serde(rename = "plotID")]
    pub plot_id: i32,
    pub subdivision: Option<i32>,
}
