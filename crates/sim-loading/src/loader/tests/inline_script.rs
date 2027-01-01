use crate::xml::parse_xml_file;

#[test]
fn test_parse_wowless_test_xml() {
    let path = std::path::Path::new("Interface/TestAddOns/Wowless/test.xml");
    if !path.exists() {
        return; // Skip if Wowless addon not present
    }
    let result = parse_xml_file(path);
    assert!(
        result.is_ok(),
        "Wowless test.xml should parse: {:?}",
        result.err()
    );
}
