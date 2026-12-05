//! The parts list, `sbom.cdx.json` at the root of the repository: every package built into
//! the program, with its version, licence, `pkg:cargo` identifier and the checksum
//! `Cargo.lock` gives it, and the typefaces the interface library builds in, as `CycloneDX` 1.5
//! JSON. `cargo xtask sbom` writes it from what `cargo xtask notices` gathers, and the gate
//! holds the committed file to it. It carries no time and no serial number, so that the same
//! packages always give the same file.

use std::collections::BTreeMap;
use std::fs;

use serde_json::{Value, json};

use crate::notices::{FONTS, Package, TYPEFACES, shipped_packages};

/// The parts list, from the root of the repository.
pub const FILE: &str = "sbom.cdx.json";

/// `cargo xtask sbom`: write the parts list afresh.
pub fn write() -> Result<(), String> {
    let written = now()?;
    let path = crate::workspace_root().join(FILE);
    fs::write(&path, &written).map_err(|error| format!("could not write {FILE}: {error}"))?;
    println!("wrote {FILE}, {} bytes", written.len());
    Ok(())
}

/// Part of `cargo xtask check`: the committed parts list is what [`write()`] would write now.
pub fn up_to_date() -> Result<(), String> {
    println!("\n==> {FILE} lists every part built into Volsa as it is now");
    let committed = fs::read_to_string(crate::workspace_root().join(FILE)).ok();
    let now = now()?;
    super::held_to(FILE, committed.as_deref(), &now, "sbom", super::OUT_OF_DATE)
}

/// The parts list as it would be written now.
pub fn now() -> Result<String, String> {
    let lock = crate::workspace_root().join("Cargo.lock");
    let lock =
        fs::read_to_string(&lock).map_err(|error| format!("could not read Cargo.lock: {error}"))?;
    let version = env!("CARGO_PKG_VERSION");
    Ok(sbom(version, &shipped_packages()?, &checksums(&lock)))
}

/// The checksum `Cargo.lock` gives each package from a registry, by its name and version.
pub fn checksums(lock: &str) -> BTreeMap<(String, String), String> {
    let mut found = BTreeMap::new();
    let (mut name, mut version) = (String::new(), String::new());
    for line in lock.lines() {
        let value = |key: &str| {
            let rest = line.strip_prefix(key)?.strip_prefix(" = \"")?;
            Some(rest.trim_end().strip_suffix('"')?.to_owned())
        };
        if let Some(read) = value("name") {
            name = read;
        } else if let Some(read) = value("version") {
            version = read;
        } else if let Some(sum) = value("checksum") {
            found.insert((name.clone(), version.clone()), sum);
        }
    }
    found
}

/// The parts list of the program at `version`, built from `packages`, as text.
pub fn sbom(
    version: &str,
    packages: &[Package],
    checksums: &BTreeMap<(String, String), String>,
) -> String {
    let mut parts: Vec<Value> = packages
        .iter()
        .map(|package| library(package, checksums))
        .collect();
    if let Some(fonts) = packages.iter().find(|package| package.name == FONTS) {
        let from = format!("Built into the program from {}.", fonts.heading());
        parts.extend(TYPEFACES.iter().map(|typeface| {
            json!({
                "type": "file",
                "bom-ref": format!("typeface:{}", typeface.name),
                "name": typeface.name,
                "description": from,
                "licenses": [{"license": {"name": typeface.licence}}],
            })
        }));
    }
    let program =
        json!({"type": "application", "bom-ref": "volsa", "name": "volsa", "version": version});
    let list = json!({
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {"component": program},
        "components": parts,
    });
    let text = serde_json::to_string_pretty(&list).unwrap_or_default();
    text + "\n"
}

/// One package as a part: a library, with what is known of it.
fn library(package: &Package, checksums: &BTreeMap<(String, String), String>) -> Value {
    let purl = format!("pkg:cargo/{}@{}", package.name, package.version);
    let mut part = json!({
        "type": "library",
        "bom-ref": purl,
        "name": package.name,
        "version": package.version,
        "purl": purl,
    });
    if let Some(licence) = &package.licence {
        // The old way of writing a choice, `MIT/Apache-2.0`, is not SPDX; it means OR.
        part["licenses"] = json!([{"expression": licence.replace('/', " OR ")}]);
    }
    let key = (package.name.clone(), package.version.clone());
    if let Some(sum) = checksums.get(&key) {
        part["hashes"] = json!([{"alg": "SHA-256", "content": sum}]);
    }
    part
}
