//! WM97 DQ7 link parsing. Fields stay distinct: they are not all descriptor content.
//!
//! INFERRED seam: a truncated link decodes missing numeric fields as empty (zero),
//! matching the native parser's empty-field policy. Exceptional overflow is UNKNOWN.

use super::{ItemBonusContext, ItemDescriptor, ItemModifier};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedItemLink {
    pub descriptor: ItemDescriptor,
    pub enchant_id: u32,
    pub socket_item_ids: [u32; 3],
    pub fourth_gem_scalar: u32,
    pub link_level: u32,
    pub request_context: u32,
    pub upgrade_mask: u32,
    pub socket_bonus_groups: [Vec<u32>; 3],
    pub crafter_guid: String,
    pub trailing_scalar: u32,
}

impl ParsedItemLink {
    /// The fields of a new link, without the leading `item:`. INFERRED: the suffix, the unique ID
    /// and the legacy upgrades, which the parser discards, stay empty. The client writes the level
    /// and the specialization of the character; a link without them gets the values of
    /// `character`.
    pub(crate) fn payload(&self, character: LinkCharacter) -> String {
        let descriptor = &self.descriptor;
        let mut fields = vec![descriptor.item_id, self.enchant_id];
        fields.extend(self.socket_item_ids);
        fields.extend([self.fourth_gem_scalar, 0, 0]);
        fields.push(nonzero_or(self.link_level, character.level));
        fields.push(nonzero_or(self.request_context, character.specialization));
        fields.push(0);
        push_bonus_fields(&mut fields, descriptor.bonus_context.as_ref());
        fields.push(descriptor.modifiers.len() as u32);
        for modifier in &descriptor.modifiers {
            fields.extend([u32::from(modifier.key), modifier.value]);
        }
        for group in &self.socket_bonus_groups {
            push_counted(&mut fields, group);
        }
        let numbers: Vec<_> = fields.into_iter().map(field_text).collect();
        let trailing = field_text(self.trailing_scalar);
        format!("{}:{}:{trailing}", numbers.join(":"), self.crafter_guid)
    }
}

/// The level and the specialization in the links that the client builds.
#[derive(Clone, Copy)]
pub(crate) struct LinkCharacter {
    pub level: u32,
    pub specialization: u32,
}

fn nonzero_or(value: u32, default: u32) -> u32 {
    if value == 0 { default } else { value }
}

fn push_bonus_fields(fields: &mut Vec<u32>, context: Option<&ItemBonusContext>) {
    let Some(context) = context else {
        fields.extend([0, 0]);
        return;
    };
    fields.push(u32::from(context.creation_context));
    push_counted(fields, &context.bonus_list_ids);
}

fn push_counted(fields: &mut Vec<u32>, values: &[u32]) {
    fields.push(values.len() as u32);
    fields.extend(values);
}

/// A zero field is empty.
fn field_text(value: u32) -> String {
    if value == 0 {
        String::new()
    } else {
        value.to_string()
    }
}

/// Parse the first `item:` link and keep the descriptor's stored bonus/modifier order.
pub fn parse_item_link(text: &str) -> Option<ParsedItemLink> {
    let payload = text.get(text.find("item:")? + 5..)?;
    parse_payload(payload, None)
}

/// A comparison identity may be a full rendered link. Strip display text
/// and bound descriptor work to the caller's actual payload.
pub(crate) fn parse_bounded_item_link(text: &str) -> Option<ParsedItemLink> {
    let (_, text) = text.split_once("item:")?;
    let payload = text.split(['|', '\0']).next()?;
    parse_payload(
        payload,
        Some(payload.bytes().filter(|value| *value == b':').count() + 1),
    )
}

fn within_payload(count: i32, field_budget: Option<usize>) -> bool {
    field_budget.is_none_or(|budget| (count.max(0) as usize) <= budget)
}

fn parse_payload(payload: &str, field_budget: Option<usize>) -> Option<ParsedItemLink> {
    let mut fields = FieldReader::new(payload);
    let item_id = fields.number()?;
    if item_id == 0 {
        return None;
    }
    let mut link = parse_prefix(&mut fields, item_id)?;
    let creation_context = fields.number()? as u8;
    let bonus_list_ids = parse_bonus_ids(&mut fields)?;
    parse_modifiers_or_upgrades(&mut fields, &mut link, field_budget)?;
    parse_socket_groups(&mut fields, &mut link, field_budget)?;
    link.crafter_guid = fields.take();
    link.trailing_scalar = fields.number()?;
    link.descriptor.bonus_context = Some(ItemBonusContext {
        creation_context,
        bonus_list_ids,
    });
    Some(link)
}

struct FieldReader<'a> {
    fields: std::str::Split<'a, char>,
}

impl<'a> FieldReader<'a> {
    fn new(payload: &'a str) -> Self {
        Self {
            fields: payload.split(':'),
        }
    }

    fn take(&mut self) -> String {
        self.fields.next().unwrap_or("").to_owned()
    }

    fn number(&mut self) -> Option<u32> {
        parse_number(&self.take())
    }

    fn signed(&mut self) -> i32 {
        parse_signed(&self.take())
    }

    fn discard(&mut self) {
        self.take();
    }
}

fn parse_prefix(fields: &mut FieldReader<'_>, item_id: u32) -> Option<ParsedItemLink> {
    let mut link = ParsedItemLink {
        descriptor: ItemDescriptor::catalog(item_id),
        enchant_id: fields.number()?,
        socket_item_ids: [fields.number()?, fields.number()?, fields.number()?],
        fourth_gem_scalar: fields.number()?,
        ..ParsedItemLink::default()
    };
    // Fields 7 (suffix) and 8 (unique ID) are consumed and discarded.
    fields.discard();
    fields.discard();
    link.link_level = fields.number()?;
    link.request_context = fields.number()?;
    link.upgrade_mask = fields.number()?;
    Some(link)
}

fn parse_bonus_ids(fields: &mut FieldReader<'_>) -> Option<Vec<u32>> {
    let bonus_count = fields.number()?;
    if bonus_count >= 16 {
        return None;
    }
    let mut bonus_list_ids = Vec::new();
    for _ in 0..bonus_count {
        bonus_list_ids.push(fields.number()?);
    }
    Some(bonus_list_ids)
}

fn parse_modifiers_or_upgrades(
    fields: &mut FieldReader<'_>,
    link: &mut ParsedItemLink,
    field_budget: Option<usize>,
) -> Option<()> {
    if link.upgrade_mask == 0 {
        parse_modifiers(fields, link, field_budget)
    } else {
        discard_legacy_upgrade_fields(fields, link.upgrade_mask);
        Some(())
    }
}

fn parse_modifiers(
    fields: &mut FieldReader<'_>,
    link: &mut ParsedItemLink,
    field_budget: Option<usize>,
) -> Option<()> {
    let pairs = fields.signed();
    if !within_payload(pairs, field_budget.map(|budget| budget / 2)) {
        return None;
    }
    for _ in 0..pairs.max(0) {
        let key = fields.number()? as u8;
        let value = fields.number()?;
        apply_modifier(&mut link.descriptor.modifiers, key, value);
    }
    Some(())
}

fn discard_legacy_upgrade_fields(fields: &mut FieldReader<'_>, upgrade_mask: u32) {
    // Legacy upgrade bits consume one discardable field each; they are not modifiers.
    for bit in 0..30 {
        if upgrade_mask >> bit & 1 == 1 {
            fields.discard();
        }
    }
}

fn parse_socket_groups(
    fields: &mut FieldReader<'_>,
    link: &mut ParsedItemLink,
    field_budget: Option<usize>,
) -> Option<()> {
    for group in &mut link.socket_bonus_groups {
        let count = fields.signed();
        if !within_payload(count, field_budget) {
            return None;
        }
        for _ in 0..count.max(0) {
            group.push(fields.number()?);
        }
    }
    Some(())
}

/// WM97 DQ1: nonzero updates the first matching entry or appends; zero removes the first.
fn apply_modifier(modifiers: &mut Vec<ItemModifier>, key: u8, value: u32) {
    match modifiers.iter().position(|entry| entry.key == key) {
        Some(index) if value == 0 => {
            modifiers.remove(index);
        }
        Some(index) => modifiers[index].value = value,
        None if value != 0 => modifiers.push(ItemModifier { key, value }),
        None => {}
    }
}

fn parse_number(text: &str) -> Option<u32> {
    if text.is_empty() {
        return Some(0);
    }
    let (radix, digits) = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(digits) => (16, digits),
        None => (10, text),
    };
    u32::from_str_radix(digits, radix).ok()
}

fn parse_signed(text: &str) -> i32 {
    match text.strip_prefix('-') {
        Some(rest) => parse_number(rest).map_or(0, |value| (value as i32).wrapping_neg()),
        None => parse_number(text).map_or(0, |value| value as i32),
    }
}

#[cfg(test)]
mod bounded_tests {
    use super::*;

    #[test]
    fn comparison_link_uses_payload_and_rejects_unrepresented_declared_fields() {
        let link = parse_bounded_item_link("|cnIQ3:|Hitem:211993|h[Catalog helm]|h|r").unwrap();
        assert_eq!(link.descriptor.item_id, 211993);
        assert!(parse_bounded_item_link("item:211993:0:0:0:0:0:0:0:0:0:0:0:30").is_none());
    }

    #[test]
    fn new_link_keeps_the_fields_of_the_parsed_link() {
        let character = LinkCharacter {
            level: 80,
            specialization: 70,
        };
        let full =
            "19168:1:2:3:4:5:::50:2::3:2:5809:5810:2:9:70:10:80:2:101:102:1:103::Player-1-ABC:99";
        let parsed = parse_bounded_item_link(&format!("item:{full}")).unwrap();
        assert_eq!(parsed.payload(character), full);
        let short = parse_bounded_item_link("item:19168").unwrap();
        assert_eq!(short.payload(character), "19168::::::::80:70:::::::::");
    }
}
