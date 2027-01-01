use super::{
    Build, Catalog, Endpoints, MAX_ADDON_BYTES, Machine, ModSource, RenodxMod, load_catalog,
};
use anyhow::{Context as _, Result};
use std::path::Path;

pub(super) const ID: &str = "marat569:ue-extended";
const TITLE: &str = "Unreal Engine Extended";
const FILE: &str = "renodx-ue-extended.addon64";

impl ModSource {
    pub fn renodx_label(&self) -> &str {
        if self.id == ID { TITLE } else { &self.title }
    }
}

impl RenodxMod {
    pub fn install_label(&self) -> String {
        if self.id == ID {
            format!("{} (marat569, x64)", self.title)
        } else {
            self.label()
        }
    }
}

fn entry(builds: Vec<Build>) -> RenodxMod {
    RenodxMod {
        id: ID.into(),
        title: TITLE.into(),
        variant: None,
        games: Vec::new(),
        exes: Vec::new(),
        status: None,
        generic: false,
        builds,
    }
}

pub(super) fn offer(catalog: &mut Catalog) {
    let item = entry(Vec::new());
    let key = super::fold(&item.label());
    let pos = catalog
        .mods
        .partition_point(|m| super::fold(&m.label()) < key);
    catalog.mods.insert(pos, item);
}

pub(super) async fn catalog(cache: &Path, fresh: bool) -> Result<Catalog> {
    let endpoints = Endpoints {
        index: "https://github.com/marat569/renodx/releases/download/snapshot/games-index.json"
            .into(),
        release: "https://api.github.com/repos/marat569/renodx/releases/tags/snapshot".into(),
        downloads: "https://github.com/marat569/renodx/releases/download/snapshot/".into(),
    };
    let source = load_catalog(
        &endpoints,
        &cache.join("marat569"),
        fresh,
        "renodx:marat569:snapshot",
    )
    .await?;
    from_catalog(&source)
}

fn from_catalog(source: &Catalog) -> Result<Catalog> {
    let build = source
        .get("unrealextended")
        .and_then(|m| m.build_for(Machine::X64))
        .filter(|b| b.name == FILE && (1..=MAX_ADDON_BYTES).contains(&b.size))
        .context("RenoDX Unreal Engine Extended is missing from marat569's snapshot")?;
    Ok(Catalog {
        mods: vec![entry(vec![build.clone()])],
    })
}

#[cfg(test)]
mod tests {
    use super::super::{DetectedEngine, MatchKind, tests::catalog};
    use super::*;
    use crate::pe::tests::build_pe;

    #[test]
    fn extended_keeps_the_publisher_in_confirmations_but_not_saved_labels() {
        let item = entry(Vec::new());
        let mut source = item.source();
        assert_eq!(source.title, "Unreal Engine Extended");
        assert_eq!(
            item.install_label(),
            "Unreal Engine Extended (marat569, x64)"
        );
        source.title = "Unreal Engine Extended (marat569, x64)".into();
        assert_eq!(source.renodx_label(), "Unreal Engine Extended");
    }

    #[test]
    fn unreal_default_needs_a_confirmed_x64_renderer() {
        let mut picker = catalog();
        offer(&mut picker);
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let dir = root.join("Game/Binaries/Win64");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("Game-Win64-Shipping.exe");
        let legacy = picker.get("unrealengine").unwrap();
        let extended = picker.get(ID).unwrap();
        let suggest = |machine| picker.suggest_for_game("Valor Mortis", root, Some(&exe), machine);
        assert_eq!(suggest(None).0, [legacy]);
        std::fs::write(&exe, build_pe(0x014c, &["d3d11.dll"], &[])).unwrap();
        assert_eq!(suggest(None).0, [legacy]);
        std::fs::write(&exe, build_pe(0x8664, &["d3d11.dll"], &[])).unwrap();
        let (mods, kind) = suggest(None);
        assert_eq!(mods, [extended, legacy]);
        assert_eq!(kind, Some(MatchKind::Engine(DetectedEngine::Unreal)));
        assert_eq!(suggest(Some(Machine::X86)).0, [legacy]);
    }

    #[test]
    fn game_matches_beat_extended_even_behind_a_launcher() {
        let mut picker = catalog();
        offer(&mut picker);
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("Engine/Binaries")).unwrap();
        let launcher = root.join("Launcher.exe");
        std::fs::write(&launcher, build_pe(0x014c, &["kernel32.dll"], &[])).unwrap();
        std::fs::write(
            root.join("Hades2.exe"),
            build_pe(0x8664, &["d3d11.dll"], &[]),
        )
        .unwrap();
        for title in ["Hades II", "Hades 2", "Unlisted"] {
            let (mods, kind) = picker.suggest_for_game(title, root, Some(&launcher), None);
            assert_eq!(kind, Some(MatchKind::Exact));
            assert!(mods.iter().any(|m| m.id == "hades2"));
            assert!(!mods.iter().any(|m| m.id == ID));
        }
    }

    #[test]
    fn x64_alone_does_not_suggest_extended() {
        let mut picker = catalog();
        offer(&mut picker);
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("UnityPlayer.dll"), []).unwrap();
        let (mods, _) = picker.suggest_for_game("Unknown", temp.path(), None, Some(Machine::X64));
        assert!(!mods.iter().any(|m| m.id == ID));
    }

    #[test]
    fn only_the_named_x64_build_is_accepted() {
        let mut item = entry(Vec::new());
        item.id = "unrealextended".into();
        let mut source = Catalog { mods: vec![item] };
        for (name, machine, size) in [
            ("renodx-other.addon64", Machine::X64, 1),
            (FILE, Machine::X86, 1),
            (FILE, Machine::X64, 0),
            (FILE, Machine::X64, MAX_ADDON_BYTES + 1),
        ] {
            source.mods[0].builds = vec![Build {
                name: name.into(),
                machine,
                size,
                built: String::new(),
                sha256: "a".repeat(64),
                url: String::new(),
            }];
            assert!(from_catalog(&source).is_err());
        }
    }
}
