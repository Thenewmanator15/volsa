//! The tests of the parts list, on made-up packages and a made-up `Cargo.lock`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::sbom::{checksums, sbom};
use crate::notices::{FONTS, Package, TYPEFACES};

const LOCK: &str = "version = 4

[[package]]
name = \"made-up-maths\"
version = \"1.2.3\"
source = \"registry+https://github.com/rust-lang/crates.io-index\"
checksum = \"aaaa\"
dependencies = [
 \"made-up-words\",
]

[[package]]
name = \"volsa-core\"
version = \"0.8.0\"

[[package]]
name = \"made-up-words\"
version = \"0.1.0\"
source = \"registry+https://github.com/rust-lang/crates.io-index\"
checksum = \"bbbb\"
";

fn package(name: &str, version: &str, licence: Option<&str>) -> Package {
    Package {
        name: name.to_owned(),
        version: version.to_owned(),
        licence: licence.map(str::to_owned),
        repository: None,
        homepage: None,
        authors: Vec::new(),
        folder: PathBuf::from("made-up"),
        licence_file: None,
        from_crates_io: true,
    }
}

fn key(name: &str, version: &str) -> (String, String) {
    (name.to_owned(), version.to_owned())
}

#[test]
fn the_lock_gives_the_checksum_of_each_package_from_a_registry() {
    let read = checksums(LOCK);
    let mut expected = BTreeMap::new();
    expected.insert(key("made-up-maths", "1.2.3"), "aaaa".to_owned());
    expected.insert(key("made-up-words", "0.1.0"), "bbbb".to_owned());
    assert_eq!(read, expected);
    // The same whatever ends the lines.
    assert_eq!(checksums(&LOCK.replace('\n', "\r\n")), expected);
}

/// The parts list of two made-up packages, read back.
fn made_up() -> Value {
    let packages = [
        package("made-up-maths", "1.2.3", Some("MIT/Apache-2.0")),
        package("made-up-words", "0.1.0", None),
    ];
    let written = sbom("9.9.9", &packages, &checksums(LOCK));
    assert!(
        written.ends_with("}\n") && !written.ends_with("\n\n"),
        "{written}"
    );
    serde_json::from_str(&written).expect("the parts list is JSON")
}

#[test]
fn the_parts_list_is_cyclonedx_1_5_naming_volsa_at_its_version() {
    let read = made_up();
    assert_eq!(read["bomFormat"], "CycloneDX");
    assert_eq!(read["specVersion"], "1.5");
    assert_eq!(read["version"], 1);
    let volsa =
        json!({"type": "application", "bom-ref": "volsa", "name": "volsa", "version": "9.9.9"});
    assert_eq!(read["metadata"]["component"], volsa);
}

#[test]
fn each_package_is_a_library_with_its_purl_licence_and_checksum() {
    let read = made_up();
    let maths = json!({
        "type": "library",
        "bom-ref": "pkg:cargo/made-up-maths@1.2.3",
        "name": "made-up-maths",
        "version": "1.2.3",
        "purl": "pkg:cargo/made-up-maths@1.2.3",
        "licenses": [{"expression": "MIT OR Apache-2.0"}],
        "hashes": [{"alg": "SHA-256", "content": "aaaa"}],
    });
    assert_eq!(read["components"][0], maths);
    // A package whose manifest names no licence is listed without one.
    assert_eq!(read["components"][1]["licenses"], Value::Null);
    assert_eq!(read["components"].as_array().map(Vec::len), Some(2));
}

#[test]
fn the_typefaces_built_in_are_parts_of_their_own() {
    let packages = [package(FONTS, "0.36.0", Some("MIT OR Apache-2.0"))];
    let written = sbom("9.9.9", &packages, &BTreeMap::new());
    let read: Value = serde_json::from_str(&written).expect("JSON");
    let parts = read["components"].as_array().cloned().unwrap_or_default();
    assert_eq!(parts.len(), 1 + TYPEFACES.len());
    let first = &parts[1];
    assert_eq!(first["type"], "file");
    assert_eq!(first["name"], TYPEFACES[0].name);
    assert_eq!(
        first["licenses"][0]["license"]["name"],
        TYPEFACES[0].licence
    );
    let from = format!("Built into the program from {FONTS} 0.36.0.");
    assert_eq!(first["description"], from.as_str());
}

#[test]
fn the_parts_list_is_the_same_each_time_it_is_written() {
    let packages = [package("made-up-maths", "1.2.3", Some("MIT"))];
    let once = sbom("9.9.9", &packages, &checksums(LOCK));
    assert_eq!(once, sbom("9.9.9", &packages, &checksums(LOCK)));
}
