//! Weapon skills of a shipped Forever session. SCENARIO DATA: the ranks are at the cap of the level.
//! See `docs/specs/weapon-defense-skills.md`.

use super::SimState;
use crate::c_api::c_skill_info::SkillLine;
use crate::lua_api::globals::unit_stats::weapon_skill::slot_line;

const ROWS: &str = include_str!("../../../../../data/blizzard/spellbook/skill-lines-wowforever.tsv");
/// Rows of SkillLineCategory. The ID of a header is the one of its category (`SkillsFrame.lua:137`).
const PROFESSIONS: i32 = 11;
const WEAPON_SKILLS: i32 = 6;
const WEAPON_SLOTS: [i32; 3] = [16, 17, 18];

struct Row {
    id: i32,
    class_mask: u32,
    name: &'static str,
    description: &'static str,
}

fn rows() -> impl Iterator<Item = Row> {
    let lines = ROWS.lines().filter(|line| !line.starts_with('#'));
    lines.map(|line| parse(line).unwrap_or_else(|| panic!("bad skill line row: {line}")))
}

fn parse(line: &'static str) -> Option<Row> {
    let mut fields = line.split('\t');
    Some(Row {
        id: fields.next()?.parse().ok()?,
        class_mask: fields.next()?.parse().ok()?,
        name: fields.next()?,
        description: fields.next()?,
    })
}

fn header(id: i32, name: &str) -> SkillLine {
    SkillLine {
        id,
        name: name.into(),
        header: true,
        ..SkillLine::default()
    }
}

impl SimState {
    /// The lines that the class has from the start and the ones of the equipped weapons, in the order of their
    /// names (INFERRED).
    pub(super) fn reseed_forever_skills(&mut self) {
        if !self.skill_info.is_seeded {
            return;
        }
        let class = 1 << (self.player.class_index - 1);
        let equipped = WEAPON_SLOTS.map(|slot| slot_line(self, slot, None));
        let cap = self.player.level * 5;
        let mut lines: Vec<_> = rows()
            .filter(|row| row.class_mask & class != 0 || equipped.contains(&Some(row.name)))
            .map(|row| SkillLine {
                id: row.id,
                name: row.name.into(),
                description: row.description.into(),
                rank: cap,
                max_rank: cap,
                category_id: WEAPON_SKILLS,
                ..SkillLine::default()
            })
            .collect();
        lines.sort_by(|left, right| left.name.cmp(&right.name));
        let headers = [
            header(PROFESSIONS, "Professions"),
            header(WEAPON_SKILLS, "Weapon Skills"),
        ];
        self.skill_info.lines = headers.into_iter().chain(lines).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_follow_the_class_and_the_level() {
        let mut sim = SimState::default();
        sim.skill_info.is_seeded = true;
        sim.player.equipped_items.clear();
        for (class, level, want) in [
            (2, 20, "Defense, Maces, Two-Handed Maces, Unarmed"),
            (8, 60, "Daggers, Defense, Staves, Unarmed, Wands"),
        ] {
            sim.player.class_index = class;
            sim.player.level = level;
            sim.reseed_forever_skills();
            let (headers, lines) = sim.skill_info.lines.split_at(2);
            assert!(headers.iter().all(|line| line.header));
            let names: Vec<_> = lines.iter().map(|line| line.name.as_str()).collect();
            assert_eq!(names.join(", "), want);
            assert!(lines.iter().all(|line| line.rank == level * 5));
        }
    }

    #[test]
    fn supplied_lines_stay() {
        let mut sim = SimState::default();
        sim.skill_info.lines = vec![header(1, "Supplied")];
        sim.reseed_forever_skills();
        assert_eq!(sim.skill_info.lines.len(), 1);
    }
}
