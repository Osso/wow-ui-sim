//! Example character state for a shipped simulator session, not native defaults.
use super::*;
#[cfg(feature = "retail-12-1-5")]
use crate::c_api::reputation_model::ReputationFaction;
use crate::lua_api::state_types::letter_stationery::DEFAULT_STATIONERY;
use crate::lua_api::state_types::{MailAttachment, MailMessage};
#[cfg(feature = "client-retail")]
use sim_inventory::BagInfo;

#[cfg(feature = "client-retail")]
mod delve_background;
#[cfg(feature = "client-retail")]
mod honor;
#[cfg(feature = "client-mists")]
mod mists_reputation;
#[cfg(feature = "client-mists")]
mod mists_wardrobe;
#[cfg(any(feature = "client-wrath", vanilla_client_api))]
mod skills;
#[cfg(vanilla_client_api)]
mod vanilla;
#[cfg(feature = "client-retail")]
mod wardrobe;
#[cfg(feature = "client-wrath")]
mod wrath;

impl SimState {
    /// Populate the interactive/default CLI game scenario before addon startup.
    pub fn populate_shipped_scenario(&mut self) {
        // The example friend of a bare state has the GUID of the local character, so the
        // unit menu of the player would show a Battle.net friend.
        #[cfg(not(feature = "client-wrath"))]
        {
            let account = &mut self.bnet_friends[0].game_accounts[0];
            account.wow_account_guid = "Player-1-00000100".into();
            account.player_guid = account.wow_account_guid.clone();
        }
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        self.seed_scenario_social();
        // Retail and PTR read achievements and reputation from the same Rust models,
        // and both models start empty.
        #[cfg(feature = "retail-12-1-5")]
        {
            self.seed_scenario_achievements();
            self.seed_scenario_reputation();
        }
        #[cfg(feature = "client-retail")]
        self.seed_retail_scenario();
        // The stock Dungeon Finder fills LFGLockList only from LFG_LOCK_INFO_RECEIVED,
        // the reply to a request that needs a connection. Retail sets it with its raids.
        #[cfg(feature = "client-ptr")]
        {
            self.lfd_lock_requests.connection_present = true;
        }
        #[cfg(feature = "client-wowforever")]
        self.seed_forever_character();
        #[cfg(feature = "client-mists")]
        {
            self.seed_scenario_catalog_shop();
            self.seed_scenario_mists_wardrobe();
            self.seed_mists_reputation();
            self.seed_scenario_mythic_map_catalog();
            self.seed_scenario_medal_limits();
        }
        self.refresh_class_kit();
        #[cfg(feature = "client-wrath")]
        {
            self.seed_wrath_character_lists();
            self.seed_scenario_achievements();
        }
        #[cfg(vanilla_client_api)]
        {
            self.seed_vanilla_reputation();
            self.seed_vanilla_skills();
        }
        self.seed_scenario_mail();
        crate::c_api::owned_stock::accept_stock(self);
    }

    #[cfg(feature = "client-retail")]
    fn seed_retail_scenario(&mut self) {
        self.seed_scenario_endgame_level();
        self.seed_scenario_dungeon_rewards();
        self.seed_scenario_catalog_shop();
        self.seed_scenario_delve_background();
        self.seed_scenario_journeys();
        self.seed_scenario_bank();
        self.seed_scenario_bags();
        self.seed_scenario_merchant();
        self.seed_scenario_raid_finder();
        self.seed_scenario_vault();
        self.seed_scenario_mythic_plus();
        self.seed_scenario_wardrobe();
        self.seed_scenario_honor();
    }

    #[cfg(feature = "client-wowforever")]
    fn seed_forever_character(&mut self) {
        let level = 20; // Authored Westfall leveling scenario, not native default.
        self.player.level = level;
        self.player.effective_level = 0; // Unscaled: effective level follows the actual level.
        self.player_xp.is_max_level = false; // The default seed is at the cap; this one is not.
        self.player.item_level = 20.0;
        self.player.equipped_items = crate::lua_api::state_defaults::default_equipped_items();
        self.player.stats = crate::lua_api::state_types::CharacterStats::compute(
            &self.player.equipped_items,
            &self.item_overrides,
            self.player.class_index,
        );
        self.player.health = 650;
        self.player.health_max = 650;
        self.seed_full_mana_pool(500);
        self.player.xp = 4_800;
        self.player.xp_max = 23_200;
        self.world.zone_name = "Westfall".into();
        self.world.zone_id = 40; // 70707 AreaTable.csv
        self.world.sub_zone_name = "Sentinel Hill".into();
        self.quest_log_selected_map_id = Some(1436.0); // 70707 UiMap.csv
        self.talents.seed_camelot_primary_config();
        self.skill_info.lines = vec![forever_defense_line(level * 5)];
        crate::c_api::c_major_factions::legacy_track::set_progress(self, 1);
    }

    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    fn seed_full_mana_pool(&mut self, amount: i32) {
        let mana = SecondaryPowerState {
            current: amount,
            max: amount,
        };
        if self.player.power_type == 0 {
            self.player.power = mana.current;
            self.player.power_max = mana.max;
        } else {
            self.player.secondary_powers.insert(0, mana);
        }
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn seed_scenario_social(&mut self) {
        self.bnet_connection.connected = true;
        self.player_bnet_account_present = true;
        self.player_bnet_info.account_id = 100_000;
        self.player_bnet_info.battle_tag = Some("SimPaladin#1000".into());
        // The original example friend duplicated the local character identity.
        self.bnet_friends[0].account_name = "Eldric".into();
        self.bnet_friends[0].battle_tag = "Eldric#1234".into();
        let account = &mut self.bnet_friends[0].game_accounts[0];
        account.character_name = "Eldric".into();
        self.seed_scenario_guild();
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn seed_scenario_guild(&mut self) {
        self.world.guild_id = 1;
        self.world.guild_player_rank = 2;
        self.world.guild_members = vec![
            guild_member(&self.player.name, 2, true),
            guild_member("Arthax", 0, true),
            guild_member("Sylvara", 1, true),
            guild_member("Jaina", 2, false),
        ];
        self.world.guild_num_members = self.world.guild_members.len() as i32;
        self.clubs.sync_guild(&self.world);
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_endgame_level(&mut self) {
        let level = crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
        self.player.level = level;
        self.player.effective_level = level;
        self.player.xp = 0;
        self.player.xp_max = 0;
        self.player_xp.is_max_level = true;
        // A scenario choice, not native behavior: full mana without a bonus of equipment.
        let base_mana = crate::base_mana::player_base_mana(self);
        if let Some(amount) = base_mana.filter(|&amount| amount > 0) {
            self.seed_full_mana_pool(amount);
        }
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_dungeon_rewards(&mut self) {
        use crate::lua_api::state::LfgTooltipRewardGroup;
        // Explicit example host reward snapshot, not a native reward amount.
        let dungeon = self
            .lfd_dungeons
            .iter()
            .find(|row| row.dungeon_id == 2748)
            .expect("Midnight Season 1 scenario random heroic");
        self.lfg_tooltip_reward_groups = vec![LfgTooltipRewardGroup {
            dungeon_id: dungeon.dungeon_id,
            dungeon_type_id: dungeon.type_id,
            money_amount: 123400,
            ..Default::default()
        }];
        self.lfg_tooltip_rewards_ready = true;
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wrath"))]
    fn seed_scenario_achievements(&mut self) {
        use crate::c_api::c_calendar::CivilDateTime;
        // Explicit example completion history, not native player defaults.
        for (id, month, day) in [(6, 3, 7), (503, 4, 12), (116, 5, 19)] {
            self.world.earned_achievements.insert(id);
            self.world.achievement_completion_dates.insert(
                id,
                CivilDateTime {
                    year: 2026,
                    month,
                    day,
                    hour: 12,
                    minute: 0,
                },
            );
        }
        #[cfg(feature = "retail-12-1-5")]
        crate::c_api::c_content_tracking::seed_scenario_achievement_catalog(self);
    }

    #[cfg(any(feature = "client-retail", feature = "client-mists"))]
    fn seed_scenario_catalog_shop(&mut self) {
        use crate::c_api::c_catalog_shop_products::CatalogShopSectionInfo;
        let catalog = &mut self.catalog_shop_products;
        let product_id = seed_featured_catalog_product(catalog);
        for category in catalog.categories.iter().filter(|row| row.available) {
            catalog.sections.insert(
                (category.id, 1),
                CatalogShopSectionInfo {
                    id: 1.0,
                    display_name: "Featured".into(),
                    product_ids: vec![product_id],
                    parent_catalog_shop_category_info_id: Some(f64::from(category.id)),
                    ..Default::default()
                },
            );
        }
    }

    #[cfg(feature = "retail-12-1-5")]
    fn seed_scenario_reputation(&mut self) {
        self.reputation.factions = vec![
            faction(72, "Stormwind", 6, 9_000, 21_000, 13_400),
            faction(47, "Ironforge", 5, 3_000, 9_000, 6_200),
            faction(2590, "Council of Dornogal", 5, 0, 2_500, 1_450),
            faction(2570, "Hallowfall Arathi", 5, 0, 2_500, 800),
            faction(2710, "Silvermoon Court", 5, 0, 2_500, 1_250),
            faction(2696, "Amani Tribe", 5, 0, 2_500, 450),
        ];
        self.reputation.watched_faction_id = Some(2710);
        self.seed_scenario_renown();
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_journeys(&mut self) {
        for (id, name, kit, threshold, level) in [
            (2796, "Delves: Season 2", "delve", 4200, 3),
            (2808, "Preyhunter's Journey", "prey", 4000, 4),
        ] {
            let data = scenario_journey(id, name, kit, threshold, level);
            let levels = (1..=data.max_level)
                .map(|rank| RenownLevelInfo {
                    faction_id: id,
                    level: rank,
                    locked: rank > level,
                    is_milestone: false,
                    is_capstone: rank == data.max_level,
                })
                .collect();
            self.major_faction_renown_levels.insert(id, levels);
            self.major_factions.insert(id, data);
        }
    }

    #[cfg(feature = "retail-12-1-5")]
    fn seed_scenario_renown(&mut self) {
        for (id, level, earned) in [
            (2590, 12, 1450),
            (2570, 8, 800),
            (2710, 7, 1250),
            (2696, 4, 450),
        ] {
            let row = self
                .major_factions
                .get_mut(&id)
                .expect("scenario faction catalog");
            row.renown_level = level;
            row.renown_reputation_earned = earned;
            for entry in self
                .major_faction_renown_levels
                .get_mut(&id)
                .expect("scenario renown levels")
            {
                entry.locked = entry.level > level;
            }
            let faction = self
                .reputation
                .factions
                .iter_mut()
                .find(|f| i64::from(f.faction_id) == id)
                .expect("scenario reputation row");
            faction.is_account_wide = true;
        }
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_bank(&mut self) {
        use crate::c_api::forever_startup::bank_access::BankAccess;
        const CHARACTER_BANK: i32 = 0;
        const TAB_CAPACITY: i32 = 98;
        let bank = &mut self.forever_startup;
        bank.viewable_bank_types = vec![CHARACTER_BANK];
        bank.bank_access
            .insert(CHARACTER_BANK, BankAccess::default());
        let tabs = [(6, "Crafting", 133216), (7, "Equipment", 134583)];
        bank.purchased_bank_tabs.insert(
            CHARACTER_BANK,
            tabs.iter()
                .map(|&(id, name, icon)| scenario_bank_tab(id, name, icon))
                .collect(),
        );
        for (id, name, _) in tabs {
            self.bag_info
                .insert(id as i32, scenario_bag(name, TAB_CAPACITY, None));
        }
        self.bank_purchased_slots = tabs.len() as i32;
        self.insert_scenario_items(&[
            (6, 1, 2840, 36),
            (6, 2, 23445, 24),
            (7, 1, 2852, 1),
            (7, 2, 39086, 1),
        ]);
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_bags(&mut self) {
        const NETHERWEAVE_BAG: u32 = 21841;
        for id in 1..=4 {
            let inventory_slot = sim_inventory::carried_bag_inventory_slot(id)
                .expect("carried bag has inventory slot");
            let mut bag = scenario_bag("Netherweave Bag", 16, Some(inventory_slot));
            bag.item_id = Some(NETHERWEAVE_BAG);
            self.bag_info.insert(id, bag);
            let worn = EquippedItem::new(NETHERWEAVE_BAG);
            self.player.equipped_items.insert(inventory_slot, worn);
        }
        self.insert_scenario_items(&[
            (1, 1, 159, 10),
            (1, 2, 2840, 12),
            (2, 1, 2835, 20),
            (3, 1, 23445, 16),
            (4, 1, 36916, 8),
        ]);
    }

    #[cfg(feature = "client-retail")]
    fn insert_scenario_items(&mut self, rows: &[(i32, i32, u32, i32)]) {
        for &(bag, slot, item_id, stack_count) in rows {
            self.bag_items.insert(
                (bag, slot),
                BagItem {
                    item_id,
                    stack_count,
                    hyperlink: None,
                    owned_identity: None,
                    durability: None,
                    applied_transmog: None,
                },
            );
        }
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_raid_finder(&mut self) {
        self.lfd_lock_requests.connection_present = true;
        self.lfd_dungeons.retain(|row| row.max_players <= 5);
        let source =
            include_str!("../../../data/db2/retail-12.1.5.70688/raid-finder-seed-source.tsv");
        self.lfd_dungeons
            .extend(source.lines().skip(1).map(scenario_raid));
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_merchant(&mut self) {
        // Scenario vendor; the pinned display has no static portrait texture.
        self.merchant_npc = Some(MerchantNpcIdentity {
            name: "Harggan".into(),
            creature_id: 168608,
            display_id: 7383,
        });
        let offers = [(159, 25), (18567, 30_000), (2835, 8)];
        self.merchant_items = offers.iter().map(|&(id, _)| id).collect();
        self.merchant_offer_costs = offers
            .iter()
            .enumerate()
            .map(|(index, &(_, price))| {
                (
                    index as u32,
                    MerchantCostRecord {
                        price,
                        ..Default::default()
                    },
                )
            })
            .collect();
    }

    fn seed_scenario_mail(&mut self) {
        if !matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::WowForever
        ) {
            return;
        }
        let (gift_subject, gift) = crate::lua_api::state_defaults::CLIENT_ITEMS.mail_gift;
        self.player.inbox = vec![
            scenario_mail(1, "Arthax", "Crafting materials", 2840, 20, 18.0),
            scenario_mail(2, "Sylvara", "Spare supplies", 159, 10, 12.0),
            scenario_mail(3, "Jaina", gift_subject, gift, 15, 26.0),
        ];
        self.player.refresh_pending_mail_senders();
        self.player.next_mail_id = 4;
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_vault(&mut self) {
        self.world.great_vault_activities = SCENARIO_VAULT_ROWS
            .into_iter()
            .map(
                |(id, activity_type, index, threshold, progress, level, activity_tier_id)| {
                    GreatVaultActivity {
                        id,
                        activity_type,
                        index,
                        threshold,
                        progress,
                        level,
                        activity_tier_id,
                        raid_string: (activity_type == 3).then(|| SCENARIO_RAID_CAPTION.into()),
                        rewards: Vec::new(),
                    }
                },
            )
            .collect();
        self.seed_scenario_world_vault();
        self.vault_season.seed_dungeon_tiers();
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_world_vault(&mut self) {
        use crate::c_api::c_weekly_rewards::ActivityTierProgress;
        // Authored scenario completion records (not a native player snapshot).
        // Tier ID 0 remains unsupplied, as for the existing World threshold rows.
        let completed = ActivityTierProgress {
            activity_tier_id: 0,
            difficulty: 8,
            num_points: 3,
        };
        for (id, index, threshold) in [(207, 1, 2), (208, 2, 4), (209, 3, 8)] {
            self.world.great_vault_activities.push(GreatVaultActivity {
                id,
                activity_type: 6,
                index,
                threshold,
                progress: completed.num_points as i32,
                level: if threshold <= completed.num_points as i32 {
                    completed.difficulty as i32
                } else {
                    0
                },
                activity_tier_id: completed.activity_tier_id,
                raid_string: None,
                rewards: Vec::new(),
            });
        }
        self.weekly_reward_progress.insert(6, vec![completed]);
    }

    #[cfg(feature = "client-retail")]
    fn seed_scenario_mythic_plus(&mut self) {
        let season = self.mythic_plus.display_season_id;
        self.mythic_plus.current_season = season;
        self.mythic_plus.ui_season_number = Some(2); // DisplaySeason 37.
        self.seed_scenario_mythic_map_catalog();
        for affix in &mut self.mythic_plus.current_affixes {
            affix.season_id = season;
        }
        self.mythic_plus.owned_keystone = Some(OwnedKeystone {
            level: 9,
            challenge_map_id: 399,
        });
        self.mythic_plus.run_history = scenario_runs(season);
        self.mythic_plus.weekly_best_per_map = self
            .mythic_plus
            .run_history
            .iter()
            .map(|run| (run.map_challenge_mode_id, scenario_weekly_best(run)))
            .collect();
        self.mythic_plus.season_best_per_map = self
            .mythic_plus
            .weekly_best_per_map
            .iter()
            .map(|(&map, best)| (map, (Some(best.clone()), None)))
            .collect();
    }

    #[cfg(feature = "client-mists")]
    fn seed_scenario_medal_limits(&mut self) {
        use crate::c_api::challenge_run::medals::MedalLimits;
        for (id, count, seconds) in SCENARIO_MEDAL_LIMITS {
            let limits = MedalLimits { count, seconds };
            self.challenge_run.medal_limits.insert(id, limits);
        }
    }

    #[cfg(any(feature = "client-retail", feature = "client-mists"))]
    fn seed_scenario_mythic_map_catalog(&mut self) {
        use crate::c_api::challenge_run::MapInfo;
        for &(id, name, map_id, seconds, texture, background) in SCENARIO_MYTHIC_MAPS {
            self.challenge_run.maps.insert(
                id,
                MapInfo {
                    name: name.into(),
                    id,
                    time_limit: f64::from(seconds),
                    texture: Some(f64::from(texture)),
                    background: f64::from(background),
                    map_id,
                },
            );
        }
    }
}

// INFERRED scenario selection from actual 70688 DB2 threshold/tier records;
// see data/db2/retail-12.1.5.70688/weekly-reward-vault-provenance.json.
// IDs, threshold type and threshold come from the export; progress is fixture state.
// Non-dungeon tier identity is not supplied (0), not a claimed native tier.
#[cfg(feature = "client-retail")]
const SCENARIO_RAID_CAPTION: &str = "Defeat %d Midnight Season 2 |4Boss:Bosses";

#[cfg(feature = "client-retail")]
const SCENARIO_VAULT_ROWS: [(u32, i32, i32, i32, i32, i32, u32); 6] = [
    (213, 1, 1, 1, 4, 8, 256),
    (214, 1, 2, 4, 4, 6, 256),
    (215, 1, 3, 8, 4, 0, 256),
    (210, 3, 1, 2, 3, 15, 0),
    (211, 3, 2, 4, 3, 0, 0),
    (212, 3, 3, 6, 3, 0, 0),
];

// INFERRED metadata join from exact DB2 rows: mythic-season-seed-provenance.json.
#[cfg(feature = "client-retail")]
const SCENARIO_MYTHIC_MAPS: &[(i32, &str, i32, i32, i32, i32)] = &[
    (249, "Kings' Rest", 1762, 1980, 2178730, 2179221),
    (250, "Temple of Sethraliss", 1877, 1920, 2178734, 2179224),
    (399, "Ruby Life Pools", 2521, 1680, 4746639, 4880618),
    (584, "The Blinding Vale", 2859, 1800, 7478534, 7480222),
    (585, "Voidscar Arena", 2923, 1800, 7479112, 7480221),
    (586, "Den of Nalorakk", 2825, 1920, 7478536, 7480226),
    (587, "Murder Row", 2813, 2040, 7467179, 7480225),
    (588, "Altar of Fangs", 2993, 1800, 7956176, 7956210),
];

// The nine rows of MapChallengeMode, build 5.5.4.70268: ID, name, map and CriteriaCount_0 as the
// time limit. That table has no icon: INFERRED, the icon and popup background (none) are those of
// the heroic LFGDungeons row of the map in the same build.
#[cfg(feature = "client-mists")]
const SCENARIO_MYTHIC_MAPS: &[(i32, &str, i32, i32, i32, i32)] = &[
    (2, "Temple of the Jade Serpent", 960, 2700, 632363, 0),
    (56, "Stormstout Brewery", 961, 2700, 632362, 0),
    (57, "Gate of the Setting Sun", 962, 2700, 632357, 0),
    (58, "Shado-Pan Monastery", 959, 3600, 632361, 0),
    (59, "Siege of Niuzao Temple", 1011, 3000, 643269, 0),
    (60, "Mogu'shan Palace", 994, 2700, 632359, 0),
    (76, "Scholomance", 1007, 3300, 136355, 0),
    (77, "Scarlet Halls", 1001, 2700, 643268, 0),
    (78, "Scarlet Monastery", 1004, 2700, 136354, 0),
];

// Field 4 (the medal count; an export can give it another name) and CriteriaCount of the same rows.
#[cfg(feature = "client-mists")]
const SCENARIO_MEDAL_LIMITS: [(i32, i32, [i32; 5]); 9] = [
    (2, 5, [2700, 1500, 900, 615, 480]),
    (56, 5, [2700, 1260, 720, 495, 375]),
    (57, 5, [2700, 1320, 780, 480, 315]),
    (58, 5, [3600, 2100, 1260, 840, 600]),
    (59, 5, [3000, 1800, 1050, 735, 585]),
    (60, 5, [2700, 1440, 720, 495, 380]),
    (76, 5, [3300, 1980, 1140, 615, 405]),
    (77, 5, [2700, 1320, 780, 480, 240]),
    (78, 5, [2700, 1320, 780, 540, 315]),
];

#[cfg(feature = "client-retail")]
fn scenario_runs(season: i32) -> Vec<MythicPlusRun> {
    [
        (399, 8, 1_490, 220.0),
        (250, 6, 1_640, 184.0),
        (249, 7, 1540, 205.0),
        (584, 6, 1720, 182.0),
    ]
    .into_iter()
    .map(
        |(map_challenge_mode_id, level, duration_sec, run_score)| MythicPlusRun {
            map_challenge_mode_id,
            level,
            duration_sec,
            run_score,
            completed: true,
            season,
            this_week: true,
            completion_date: Some(scenario_run_date()),
        },
    )
    .collect()
}

#[cfg(feature = "client-retail")]
fn scenario_run_date() -> crate::c_api::c_mythic_plus_calendar::CalendarTime {
    // Authored weekly snapshot, Wednesday, November 25, 2026.
    crate::c_api::c_mythic_plus_calendar::CalendarTime {
        year: 2026,
        month: 11,
        month_day: 25,
        weekday: 4,
        hour: 20,
        minute: 0,
    }
}

#[cfg(feature = "client-retail")]
fn scenario_weekly_best(run: &MythicPlusRun) -> MythicPlusWeeklyBest {
    MythicPlusWeeklyBest {
        map_challenge_mode_id: run.map_challenge_mode_id,
        level: run.level,
        duration_sec: run.duration_sec,
        score: run.run_score,
        completion_date: run.completion_date.clone(),
        affix_ids: vec![9],
        members: Vec::new(),
    }
}

#[cfg(feature = "client-retail")]
fn scenario_bank_tab(id: u32, name: &str, icon: u32) -> crate::c_api::forever_startup::BankTabData {
    crate::c_api::forever_startup::BankTabData {
        id,
        name: name.into(),
        icon,
        deposit_flags: 0,
        tab_cleanup_confirmation: String::new(),
        tab_name_edit_box_header: String::new(),
    }
}

/// The Defense line at the cap of the level; the Defense row of the character panel reads it.
/// Name, ID and description: 70707 SkillLine.csv. The rank is scenario data and does not
/// follow a later level change.
#[cfg(feature = "client-wowforever")]
fn forever_defense_line(cap: i32) -> crate::c_api::c_skill_info::SkillLine {
    crate::c_api::c_skill_info::SkillLine {
        id: 95,
        name: "Defense".into(),
        description: "Higher defense makes you harder to hit and makes monsters less likely to \
                      land a crushing blow."
            .into(),
        rank: cap,
        max_rank: cap,
        ..Default::default()
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn guild_member(name: &str, rank_index: i32, online: bool) -> GuildMember {
    GuildMember {
        name: name.into(),
        guid: None,
        rank_index,
        online,
        offline_hours: 0,
    }
}

#[cfg(feature = "retail-12-1-5")]
fn faction(
    id: i32,
    name: &str,
    reaction: i32,
    bottom: i32,
    top: i32,
    standing: i32,
) -> ReputationFaction {
    ReputationFaction {
        faction_id: id,
        name: Some(name.into()),
        description: scenario_faction_description(id),
        reaction,
        bottom,
        top,
        standing,
        can_set_inactive: true,
        ..Default::default()
    }
}

#[cfg(feature = "client-retail")]
fn scenario_journey(
    id: i64,
    name: &str,
    kit: &str,
    threshold: i32,
    level: i32,
) -> MajorFactionData {
    // INFERRED: the original Journeys consumer categorizes Delves and Prey as
    // Encounters. DB2 identifies their renown currencies and 10-level caps.
    MajorFactionData {
        faction_id: id,
        name: name.into(),
        texture_kit: kit.into(),
        expansion_filter: 11,
        max_level: 10,
        renown_level: level,
        renown_level_threshold: threshold,
        is_unlocked: true,
        should_display_as_journey: true,
        should_use_journey_reward_track: true,
        ..Default::default()
    }
}

// DB2 SubTypeID is not the public Lua queue subtype. The pinned
// FrameXMLBase/Constants.lua declares LFG_SUBTYPEID_RAID = 3.
#[cfg(feature = "client-retail")]
fn scenario_raid(line: &str) -> LfdDungeonInfo {
    let fields: Vec<_> = line.split('\t').collect();
    let num = |i: usize| fields[i].parse::<i32>().expect("raid seed integer");
    LfdDungeonInfo {
        dungeon_id: num(0),
        name: fields[1].into(),
        description: fields[2].into(),
        type_id: num(3),
        subtype_id: 3,
        expansion_level: num(5),
        difficulty: num(6),
        min_gear: num(7),
        group_id: 0,
        max_players: num(11) + num(12) + num(13),
        min_level: num(15),
        max_level: num(16),
        rec_level: num(15),
        min_rec_level: num(15),
        max_rec_level: num(16),
        map_name: fields[17].into(),
        texture_filename: String::new(),
        is_holiday: false,
        min_players: 1,
        is_scaling_dungeon: false,
        is_random: false,
        is_follower_dungeon: false,
        training_ground_kind: None,
    }
}

#[cfg(feature = "retail-12-1-5")]
fn scenario_faction_description(id: i32) -> Option<String> {
    include_str!("../../../data/db2/retail-12.1.5.70688/reputation-description-source.tsv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t');
            let faction_id = fields.next()?.parse::<i32>().ok()?;
            fields.next()?;
            (faction_id == id).then(|| fields.next().unwrap_or_default().to_owned())
        })
        .next()
}

#[cfg(feature = "client-retail")]
fn scenario_bag(name: &str, num_slots: i32, inventory_slot: Option<i32>) -> BagInfo {
    BagInfo {
        name: Some(name.into()),
        num_slots,
        family: 0,
        inventory_slot,
        item_id: None,
        hyperlink: None,
        owned_identity: None,
    }
}

fn scenario_mail(
    id: u64,
    sender: &str,
    subject: &str,
    item_id: u32,
    count: i32,
    days_left: f32,
) -> MailMessage {
    MailMessage {
        id,
        sender: sender.into(),
        subject: subject.into(),
        body: "Enjoy!".into(),
        money: 0,
        cod_amount: 0,
        items: vec![scenario_mail_attachment(item_id, count)],
        buyer_invoice: None,
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        crafting_order: None,
        days_left,
        was_read: false,
        was_returned: false,
        text_copy_eligible: false,
        text_copied: false,
        can_reply: true,
        stationery: DEFAULT_STATIONERY,
    }
}

fn scenario_mail_attachment(item_id: u32, count: i32) -> MailAttachment {
    let item = crate::items::get_item(item_id).expect("scenario item catalog");
    MailAttachment {
        item_id,
        count,
        quality: item.quality.into(),
        owned_item: None,
    }
}

#[cfg(any(feature = "client-retail", feature = "client-mists"))]
fn seed_featured_catalog_product(
    catalog: &mut crate::c_api::c_catalog_shop_products::CatalogShopProducts,
) -> i32 {
    use crate::c_api::c_catalog_shop_products::CatalogShopProductDisplayInfo;
    const PRODUCT_ID: i32 = 2003;
    catalog
        .products
        .insert(PRODUCT_ID, featured_product_info(PRODUCT_ID));
    let display = CatalogShopProductDisplayInfo {
        default_preview_model_scene_id: 1.0,
        default_card_model_scene_id: 1.0,
        default_wide_card_model_scene_id: 1.0,
        product_type: Some("Bundle".into()),
        ..Default::default()
    };
    catalog.displays.insert(PRODUCT_ID, display);
    seed_featured_bundle_children(catalog, PRODUCT_ID);
    PRODUCT_ID
}

#[cfg(any(feature = "client-retail", feature = "client-mists"))]
fn seed_featured_bundle_children(
    catalog: &mut crate::c_api::c_catalog_shop_products::CatalogShopProducts,
    bundle_id: i32,
) {
    use crate::c_api::c_catalog_shop_products::CatalogShopBundleChildInfo;
    // Shipped demo product IDs, not real store offers. Mount IDs come from MOUNT_SEEDS.
    let mounts = [(2004, 6, "Brown Horse"), (2005, 91, "Swift Palomino")];
    let children = mounts
        .iter()
        .enumerate()
        .map(|(index, &(id, mount_id, name))| {
            seed_bundle_mount(catalog, id, mount_id, name);
            CatalogShopBundleChildInfo {
                child_product_id: f64::from(id),
                display_order: (index + 1) as f64,
                quantity_in_bundle: 1.0,
            }
        })
        .collect::<Vec<_>>();
    let product = catalog.products.get_mut(&bundle_id).expect("seeded bundle");
    product.bundle_children_size = children.len() as f64;
    product.num_bundle_detail_cards = children.len() as f64;
    catalog.bundle_children.insert(bundle_id, children);
}

#[cfg(any(feature = "client-retail", feature = "client-mists"))]
fn seed_bundle_mount(
    catalog: &mut crate::c_api::c_catalog_shop_products::CatalogShopProducts,
    id: i32,
    mount_id: i32,
    name: &str,
) {
    use crate::c_api::c_catalog_shop_products::{
        CatalogShopProductDisplayInfo, CatalogShopProductInfo,
    };
    let product = CatalogShopProductInfo {
        catalog_shop_product_id: f64::from(id),
        name: name.into(),
        r#type: Some("CATALOG_SHOP_TYPE_MOUNT_GROUND".into()),
        icon_texture: "Interface\\Icons\\Ability_Mount_RidingHorse".into(),
        mount_id: f64::from(mount_id),
        ..Default::default()
    };
    let display = CatalogShopProductDisplayInfo {
        product_type: Some("Mount".into()),
        icon_file_data_id: Some(132261.0),
        default_preview_model_scene_id: 1.0,
        default_card_model_scene_id: 1.0,
        default_wide_card_model_scene_id: 1.0,
        ..Default::default()
    };
    catalog.products.insert(id, product);
    catalog.displays.insert(id, display);
}

#[cfg(any(feature = "client-retail", feature = "client-mists"))]
fn featured_product_info(id: i32) -> crate::c_api::c_catalog_shop_products::CatalogShopProductInfo {
    use crate::c_api::c_catalog_shop_products::CatalogShopProductInfo;
    CatalogShopProductInfo {
        catalog_shop_product_id: f64::from(id),
        name: "Apprentice Rider Bundle".into(),
        // GetTypeText formats this localization key, not the display type.
        r#type: Some("CATALOG_SHOP_TYPE_BUNDLE".into()),
        description: "A seeded store product used for simulator storefront coverage.".into(),
        icon_texture: "Interface\\Icons\\Ability_Mount_RidingHorse".into(),
        price: "10".into(),
        original_price: "10".into(),
        background_texture: "shop-bg-map-blue".into(),
        is_bundle: true,
        sub_items_loaded: true,
        ..Default::default()
    }
}
