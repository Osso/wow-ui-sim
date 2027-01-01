/// Name that `$parent` stands for in the regions of a frame.
pub fn region_name_parent<'a>(frame_name: &'a str, name_parent: &'a str) -> &'a str {
    if crate::loader::helpers::private_xml_children() {
        name_parent
    } else {
        frame_name
    }
}
