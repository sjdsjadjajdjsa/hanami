//! Games among the Mac's apps: app bundles in /Applications,
//! ~/Applications and /System/Applications (and one folder below each)
//! whose Info.plist puts them in a games category, the way the App Store
//! and Finder sort them. Chess, which comes with macOS, is one.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::games::{Game, Launch};

/// Launchers that list games themselves (their games are found directly),
/// and Hanami itself.
const LAUNCHERS: [&str; 9] = [
    "com.apple.games",
    "com.valvesoftware.steam",
    "com.heroicgameslauncher.hgl",
    "com.epicgames.EpicGamesLauncher",
    "com.gog.galaxy",
    "org.prismlauncher.PrismLauncher",
    "org.polymc.PolyMC",
    "org.multimc.MultiMC",
    "dev.lilygrove.hanami",
];

pub fn find() -> Vec<Game> {
    let home = dirs::home_dir().unwrap_or_default();
    find_in(&[PathBuf::from("/Applications"), home.join("Applications"), PathBuf::from("/System/Applications")])
}

fn find_in(folders: &[PathBuf]) -> Vec<Game> {
    let mut seen = HashSet::new();
    let mut games = Vec::new();
    for app in folders.iter().flat_map(|folder| bundles(folder)) {
        let Some(bundle) = desktop::app_bundle(&app) else { continue };
        if !is_game(bundle.category.as_deref()) || is_launcher(bundle.id.as_deref()) {
            continue;
        }
        // The same app in both folders (or a copy) is listed once.
        if bundle.id.as_ref().is_some_and(|id| !seen.insert(id.to_ascii_lowercase())) {
            continue;
        }
        let Some(name) = app.file_stem().and_then(|stem| stem.to_str()) else { continue };
        games.push(Game {
            group: None,
            name: name.to_owned(),
            label: "app".into(),
            launch: Launch::Open(app.to_string_lossy().into_owned()),
            icon: bundle.icon,
        });
    }
    games
}

/// The `.app` folders in `folder` and in the plain folders right under it
/// (like /Applications/Games), sorted so the list keeps its order.
fn bundles(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in entries(folder) {
        if is_app(&entry) {
            found.push(entry);
        } else if entry.is_dir() {
            found.extend(entries(&entry).into_iter().filter(|inner| is_app(inner)));
        }
    }
    found
}

fn entries(folder: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut entries: Vec<PathBuf> = read
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| !path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with('.')))
        .collect();
    entries.sort();
    entries
}

fn is_app(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("app")) && path.is_dir()
}

/// `public.app-category.games` and its kinds, like `…action-games`.
fn is_game(category: Option<&str>) -> bool {
    category.and_then(|category| category.strip_prefix("public.app-category.")).is_some_and(|kind| {
        let kind = kind.to_ascii_lowercase();
        kind == "games" || kind.ends_with("-games")
    })
}

fn is_launcher(id: Option<&str>) -> bool {
    id.is_some_and(|id| LAUNCHERS.iter().any(|launcher| launcher.eq_ignore_ascii_case(id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_categories_count_and_others_do_not() {
        for game in
            ["public.app-category.games", "public.app-category.action-games", "public.app-category.Puzzle-Games"]
        {
            assert!(is_game(Some(game)), "{game}");
        }
        for other in ["public.app-category.utilities", "public.app-category.gamesx", "games", ""] {
            assert!(!is_game(Some(other)), "{other}");
        }
        assert!(!is_game(None));
        assert!(is_launcher(Some("com.valvesoftware.Steam")));
        assert!(!is_launcher(Some("com.mattmakesgames.celeste")));
    }

    fn app(folder: &Path, name: &str, id: &str, category: &str) {
        let contents = folder.join(format!("{name}.app/Contents"));
        std::fs::create_dir_all(contents.join("Resources")).unwrap();
        std::fs::write(
            contents.join("Info.plist"),
            format!(
                "<plist version=\"1.0\"><dict><key>CFBundleIdentifier</key><string>{id}</string>\
                 <key>LSApplicationCategoryType</key><string>{category}</string>\
                 <key>CFBundleIconFile</key><string>icon</string></dict></plist>"
            ),
        )
        .unwrap();
        std::fs::write(contents.join("Resources/icon.icns"), "").unwrap();
    }

    #[test]
    fn games_are_found_in_app_folders_and_one_level_down() {
        let root = std::env::temp_dir().join(format!("hanami-mac-apps-{}", std::process::id()));
        let (system, user) = (root.join("Applications"), root.join("home/Applications"));
        app(&system, "Celeste", "com.mattmakesgames.celeste", "public.app-category.platformer-games");
        app(&system.join("Games"), "Balatro", "com.playstack.balatro", "public.app-category.card-games");
        app(&system.join("Games/Deeper"), "Too Deep", "com.example.deep", "public.app-category.games");
        app(&system, "Steam", "com.valvesoftware.steam", "public.app-category.games");
        app(&system, "Notes", "com.apple.Notes", "public.app-category.productivity");
        app(&user, "Celeste copy", "com.mattmakesgames.celeste", "public.app-category.games");
        let found = find_in(&[system.clone(), user]);
        let names: Vec<&str> = found.iter().map(|game| game.name.as_str()).collect();
        assert_eq!(names, ["Celeste", "Balatro"]);
        assert_eq!(found[0].launch, Launch::Open(system.join("Celeste.app").to_string_lossy().into_owned()));
        assert_eq!(found[0].icon, Some(system.join("Celeste.app/Contents/Resources/icon.icns")));
        assert_eq!(found[0].label, "app");
        std::fs::remove_dir_all(root).unwrap();
    }
}
