//! Save file: a small versioned text format, parsed tolerantly, written atomically.

use crate::progress::{idx, sanitize_name, Collection, MAX_BIOMES};
use crate::species::{from_name, info, ALL};
use std::fs;
use std::path::Path;

const HEADER: &str = "PETADV 1";

pub fn serialize(c: &Collection) -> String {
    let mut s = String::with_capacity(512);
    s.push_str(HEADER);
    s.push('\n');
    s.push_str(&format!("equipped={}\n", c.equipped.map(|e| info(e).name).unwrap_or("none")));
    s.push_str(&format!("blocks={:.1}\n", c.blocks));
    s.push_str(&format!("secs={:.0}\n", c.equipped_secs));
    s.push_str(&format!("claimed={}\n", c.claimed));
    let b: Vec<&str> = c.biomes.iter().map(|x| x.as_str()).collect();
    s.push_str(&format!("biomes={}\n", b.join(",")));
    for sp in ALL {
        let e = c.entry(sp);
        s.push_str(&format!("pet={};{};{};{}\n", info(sp).name, u8::from(e.owned), e.xp, e.name));
    }
    s
}

/// Parses leniently: unknown keys and bad lines are skipped. `None` only if the header is wrong.
pub fn parse(text: &str) -> Option<Collection> {
    let mut lines = text.lines();
    let first = lines.next()?.trim().trim_start_matches('\u{feff}');
    if !first.starts_with("PETADV") {
        return None;
    }
    let mut c = Collection::new();
    c.equipped = None;
    for line in lines {
        let Some((k, v)) = line.split_once('=') else { continue };
        let v = v.trim();
        match k.trim() {
            "equipped" => c.equipped = from_name(v),
            "blocks" => c.blocks = v.parse().unwrap_or(0.0),
            "secs" => c.equipped_secs = v.parse().unwrap_or(0.0),
            "claimed" => c.claimed = v.parse().unwrap_or(0),
            "biomes" => {
                for b in v.split(',').map(str::trim).filter(|b| !b.is_empty()).take(MAX_BIOMES) {
                    if b.len() <= 96 {
                        c.biomes.insert(b.to_string());
                    }
                }
            }
            "pet" => {
                let mut f = v.splitn(4, ';');
                let (Some(n), Some(o), Some(x)) = (f.next(), f.next(), f.next()) else { continue };
                let Some(sp) = from_name(n) else { continue };
                let e = &mut c.entries[idx(sp)];
                e.owned = o.trim() == "1";
                e.xp = x.trim().parse().unwrap_or(0);
                e.name = sanitize_name(f.next().unwrap_or(""));
            }
            _ => {}
        }
    }
    c.repair();
    Some(c)
}

/// Writes `path` atomically (temp file then rename) and keeps the previous file as `.bak`.
pub fn write(path: &Path, c: &Collection) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serialize(c))?;
    if path.exists() {
        let _ = fs::copy(path, path.with_extension("bak"));
    }
    fs::rename(&tmp, path)
}

/// Loads the save, falling back to the backup, then to a fresh collection.
pub fn load(path: &Path) -> Collection {
    for p in [path.to_path_buf(), path.with_extension("bak")] {
        if let Ok(t) = fs::read_to_string(&p) {
            if let Some(c) = parse(&t) {
                return c;
            }
        }
    }
    Collection::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::Species;

    fn sample() -> Collection {
        let mut c = Collection::new();
        c.walked(1234.5);
        c.visit_biome("minecraft:plains");
        c.visit_biome("minecraft:nether_wastes");
        c.entries[idx(Species::Spark)].owned = true;
        c.add_xp(Species::Spark, 300);
        c.set_name(Species::Spark, "Zappy Boi");
        c.equipped = Some(Species::Spark);
        c.equipped_secs = 90.0;
        c.claimed = 3;
        c
    }

    #[test]
    fn round_trip() {
        let a = sample();
        let b = parse(&serialize(&a)).unwrap();
        assert_eq!(b.equipped, Some(Species::Spark));
        assert_eq!(b.entry(Species::Spark), a.entry(Species::Spark));
        assert_eq!(b.biomes, a.biomes);
        assert!((b.blocks - 1234.5).abs() < 0.1);
        assert_eq!(b.claimed, 3);
        assert_eq!(b.equipped_secs, 90.0);
    }

    #[test]
    fn garbage_is_rejected_or_survived() {
        assert!(parse("").is_none());
        assert!(parse("hello").is_none());
        let c = parse("PETADV 1\npet=Nova;1;notanumber;x\nblocks=abc\nequipped=Nova\nrandom\n===\npet=Bogus;1;5;\n").unwrap();
        assert!(c.owned(Species::Nova) && c.entry(Species::Nova).xp == 0);
        assert_eq!(c.blocks, 0.0);
    }

    #[test]
    fn hostile_values_are_repaired() {
        let c = parse("PETADV 1\nequipped=Phoenix\nblocks=-5\nclaimed=4294967295\npet=Nova;0;999;Hax\n").unwrap();
        assert_eq!(c.equipped, None);
        assert_eq!(c.entry(Species::Nova).xp, 0);
        assert!(c.owned(Species::Fluffy));
    }

    #[test]
    fn newer_files_with_extra_keys_still_load() {
        let mut t = serialize(&sample());
        t.push_str("future_key=whatever\n");
        assert!(parse(&t).is_some());
    }

    #[test]
    fn file_write_load_and_backup_recovery() {
        let dir = std::env::temp_dir().join(format!("petadv_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("save.txt");
        write(&path, &sample()).unwrap();
        let mut second = sample();
        second.walked(10.0);
        write(&path, &second).unwrap();
        assert!(path.with_extension("bak").exists());
        assert!(!path.with_extension("tmp").exists());
        assert!((load(&path).blocks - 1244.5).abs() < 0.1);
        // corrupt main file: backup is used
        fs::write(&path, "\u{0}\u{0}junk").unwrap();
        assert!((load(&path).blocks - 1234.5).abs() < 0.1);
        // everything missing: fresh start
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(load(&path).owned_count(), 1);
    }
}
