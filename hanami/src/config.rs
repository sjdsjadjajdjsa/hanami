//! The settings file: where it lives, what it holds, and turning it into
//! values Hanami can use.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use toml_edit::{Array, ArrayOfTables, DocumentMut, InlineTable, value};

use crate::find::Source;
use crate::gamepad::Buttons;
use crate::games::key;
use crate::theme::Theme;

/// Written on first run, with a comment for every setting.
pub const DEFAULT: &str = r##"# Hanami settings. Changes show up the next time the panel opens.

# Key that opens and hides the panel, like "Ctrl+Alt+H" or "Super+H".
# Restart Hanami after changing it. On KDE Plasma 6 and GNOME under Wayland,
# Hanami adds this key to the desktop's own shortcuts once (apps can't grab
# keys there); change it there afterwards. On other Wayland desktops bind
# `hanami --toggle` to a key yourself. On macOS, Alt is Option and Super is
# Command (Cmd and Option work too): the default is Control+Option+H.
hotkey = "Ctrl+Alt+H"

# What happens after a game starts: "hide", "keep" or "quit".
on_launch = "hide"

# Where Hanami looks for installed games. Remove one to stop looking there.
# Linux: steam, heroic (its Epic, GOG and Amazon games), lutris, and apps
# (games in your app menu). Windows: steam, epic, gog and heroic. macOS:
# steam, epic, heroic, and apps (games among your apps). All: ports (game
# ports and rewrites, see folders and projects below) and prism (each
# Minecraft instance in Prism Launcher, PolyMC or MultiMC).
find = ["steam", "heroic", "lutris", "apps", "epic", "gog", "ports", "prism"]

# Games shown at the top of the list, by name.
favourites = []

# Your own names for games, like { "Counter-Strike 2" = "CS2" }.
rename = {}

# Found games you don't want in the list, by name.
hide = []

# Extra folders to look in for game ports and rewrites (like Ship of
# Harkinian or Zelda 64: Recompiled) and for games that come with a
# hanami-game.toml file. ~/Games, ~/Downloads and a few other usual places
# are always searched.
folders = []

# Folders with your own Rust game projects, like ["~/Projects"]. Games
# built there (a program in target/release or target/debug of a project
# that uses a game engine) are offered in the panel.
projects = []

# Game controller: hold Start and Select together for half a second to open
# or hide the panel; in the panel, up and down move, A starts, B hides.
controller = true

# The buttons held together to open the panel: start, select, guide, x, y,
# lb, rb, lt, rt, l3, r3, left, right.
controller_buttons = ["start", "select"]

# Hanami goes online at most once a day, only to GitHub: for the newest list
# of known ports and to check for a new version. false = never.
online = true

# The look. Colours are "#rrggbb" or "#rrggbbaa" (the last two digits are
# how solid: 00 see-through, ff solid). A petal.svg or petal.png next to
# this file replaces the sakura petal; see GUIDE.md, "Changing the look".
[theme]
panel = "#17141db8"
text = "#ece6ee"
dim = "#9b93a3"
accent = "#f4b6c8"
petals = 24
speed = 1.0
size = 1.0
drift = 1.0
spin = 1.0
tints = []
dots = 0

# Add your own games like this (remove the # signs):
#
# [[game]]
# name = "My Game"
# command = "~/Games/my-game/my-game"
# args = []
# dir = "~/Games/my-game"
# label = "my label"
# icon = "~/Games/my-game/icon.png"
# env = { MANGOHUD = "1" }
#
# On Windows, put paths in single quotes so the backslashes stay as they are:
# command = 'C:\Games\My Game\game.exe'
"##;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub hotkey: String,
    pub on_launch: OnLaunch,
    pub find: Vec<Source>,
    pub favourites: Vec<String>,
    pub rename: BTreeMap<String, String>,
    pub hide: Vec<String>,
    pub folders: Vec<String>,
    pub projects: Vec<String>,
    pub controller: bool,
    pub controller_buttons: Buttons,
    pub online: bool,
    pub theme: Theme,
    #[serde(rename = "game")]
    pub games: Vec<GameEntry>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: "Ctrl+Alt+H".into(),
            on_launch: OnLaunch::Hide,
            find: Source::ALL.to_vec(),
            favourites: Vec::new(),
            rename: BTreeMap::new(),
            hide: Vec::new(),
            folders: Vec::new(),
            projects: Vec::new(),
            controller: true,
            controller_buttons: Buttons::default(),
            online: true,
            theme: Theme::default(),
            games: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnLaunch {
    #[default]
    Hide,
    Keep,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameEntry {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    pub dir: Option<String>,
    pub label: Option<String>,
    pub icon: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

pub fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("hanami").join("config.toml"))
}

/// Reads the settings file, writing the commented default first if there is none.
pub fn load(path: &Path) -> Result<Config, String> {
    if !path.exists() {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't create the settings folder: {e}"))?;
        }
        std::fs::write(path, DEFAULT).map_err(|e| format!("Couldn't write the settings file: {e}"))?;
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("Couldn't read the settings file: {e}"))?;
    let mut config = parse(&text)?;
    // Settings written by 0.1 list every place there was and never mention
    // ports; they get the new place once, with a note that also marks it done.
    if config.find == OLD_FIND && !text.contains("ports") {
        edit(path, |doc| {
            add_name(doc, "find", "ports");
            if let Some(mut find) = doc.as_table_mut().key_mut("find") {
                let before = find.leaf_decor().prefix().and_then(|p| p.as_str()).unwrap_or_default().to_owned();
                find.leaf_decor_mut().set_prefix(format!(
                    "{before}# Since 0.2 also ports: game ports and rewrites, and your own Rust games.\n"
                ));
            }
        })?;
        config.find.push(Source::Ports);
    }
    // Likewise for the settings of 0.2 and the Minecraft instances.
    if config.find == [&OLD_FIND[..], &[Source::Ports]].concat() && !text.contains("prism") {
        edit(path, |doc| {
            add_name(doc, "find", "prism");
            if let Some(mut find) = doc.as_table_mut().key_mut("find") {
                let before = find.leaf_decor().prefix().and_then(|p| p.as_str()).unwrap_or_default().to_owned();
                find.leaf_decor_mut().set_prefix(format!(
                    "{before}# Since 0.2.9 also prism: each Minecraft instance in Prism Launcher, PolyMC or MultiMC.\n"
                ));
            }
        })?;
        config.find.push(Source::Prism);
    }
    Ok(config)
}

const OLD_FIND: [Source; 6] = [Source::Steam, Source::Heroic, Source::Lutris, Source::Apps, Source::Epic, Source::Gog];

/// Changes the settings file in place, keeping its comments and layout.
/// A file with a mistake in it is left alone.
pub fn edit(path: &Path, change: impl FnOnce(&mut DocumentMut)) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Couldn't read the settings file: {e}"))?;
    parse(&text)?;
    let mut doc: DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| e.to_string())?;
    change(&mut doc);
    write_atomic(path, &doc.to_string())
}

/// Writes next to `path` first, so a crash never leaves half a file. A
/// symlinked file (kept with dotfiles) is written where it points, so the
/// link stays.
pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let temp = target.with_extension("tmp");
    std::fs::write(&temp, text)
        .and_then(|()| std::fs::rename(&temp, &target))
        .map_err(|e| format!("Couldn't save {}: {e}", path.display()))
}

fn list<'a>(doc: &'a mut DocumentMut, field: &str) -> &'a mut Array {
    if !doc.get(field).is_some_and(|item| item.is_array()) {
        doc[field] = value(Array::new());
    }
    doc[field].as_array_mut().expect("just made it a list")
}

/// Adds `name` to the list `field` (like favourites) unless it's there in any spelling.
pub fn add_name(doc: &mut DocumentMut, field: &str, name: &str) {
    let names = list(doc, field);
    if !names.iter().any(|item| item.as_str().is_some_and(|item| key(item) == key(name))) {
        names.push(name);
    }
}

pub fn remove_name(doc: &mut DocumentMut, field: &str, name: &str) {
    if let Some(names) = doc.get_mut(field).and_then(|item| item.as_array_mut()) {
        names.retain(|item| item.as_str().is_none_or(|item| key(item) != key(name)));
    }
}

/// Changes a game's name: an own game's `[[game]]` entry directly, a found
/// game through `rename`, from its `original` name.
pub fn rename(doc: &mut DocumentMut, original: &str, from: &str, to: &str) {
    let named = |game: &dyn toml_edit::TableLike| {
        game.get("name").and_then(|n| n.as_str()).is_some_and(|n| key(n) == key(from))
    };
    let own = match doc.get_mut("game") {
        Some(item) if item.is_array_of_tables() => item
            .as_array_of_tables_mut()
            .and_then(|games| games.iter_mut().find(|game| named(*game)).map(|game| game["name"] = value(to))),
        Some(item) => item.as_array_mut().and_then(|games| {
            games.iter_mut().filter_map(|game| game.as_inline_table_mut()).find(|game| named(*game)).map(|game| {
                game.insert("name", to.into());
            })
        }),
        None => None,
    };
    if own.is_none() {
        if !doc.get("rename").is_some_and(|item| item.is_table_like()) {
            doc["rename"] = value(InlineTable::new());
        }
        let table = doc["rename"].as_table_like_mut().expect("just made it a table");
        let old: Vec<String> =
            table.iter().filter(|(name, _)| key(name) == key(original)).map(|(name, _)| name.to_owned()).collect();
        for name in old {
            table.remove(&name);
        }
        if key(original) != key(to) {
            table.insert(original, value(to));
        }
    }
    for field in ["favourites", "hide"] {
        if let Some(names) = doc.get_mut(field).and_then(|item| item.as_array_mut()) {
            for item in names.iter_mut() {
                if item.as_str().is_some_and(|name| key(name) == key(from)) {
                    *item = to.into();
                }
            }
        }
    }
}

/// Adds a game entry that runs `command` in `dir`: a `[[game]]` table, or
/// one more item when the file lists its games as `game = [{ ... }]`.
pub fn add_game(doc: &mut DocumentMut, name: &str, command: &Path, dir: Option<&Path>) {
    let mut game = InlineTable::new();
    game.insert("name", name.into());
    game.insert("command", command.to_string_lossy().as_ref().into());
    if let Some(dir) = dir {
        game.insert("dir", dir.to_string_lossy().as_ref().into());
    }
    if let Some(games) = doc.get_mut("game").and_then(|item| item.as_array_mut()) {
        games.push(game);
        return;
    }
    if !doc.get("game").is_some_and(|item| item.is_array_of_tables()) {
        doc["game"] = toml_edit::Item::ArrayOfTables(ArrayOfTables::new());
    }
    doc["game"].as_array_of_tables_mut().expect("just made it a list").push(game.into_table());
}

pub fn parse(text: &str) -> Result<Config, String> {
    toml::from_str(text).map_err(|error| {
        let line = error.span().map(|span| text[..span.start].matches('\n').count() + 1);
        match line {
            Some(line) => format!("Settings, line {line}: {}", error.message()),
            None => format!("Settings: {}", error.message()),
        }
    })
}

/// `~/games/x` becomes the home folder plus `games/x`; anything else is kept.
pub fn expand_home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")), dirs::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Colour;

    #[test]
    fn default_file_parses_to_default_settings() {
        assert_eq!(parse(DEFAULT), Ok(Config::default()));
    }

    #[test]
    fn colours_are_read_and_checked() {
        let config = parse("[theme]\npanel = \"#102030\"\naccent = \"#ff000080\"\npetals = 4\n").unwrap();
        assert_eq!(config.theme.panel, Colour(0x102030ff));
        assert_eq!(config.theme.accent.rgba(), (255, 0, 0, 128));
        assert_eq!(config.theme.petals, 4);
        assert_eq!(config.theme.text, Theme::default().text);
        let error = parse("[theme]\npanel = \"red\"\n").unwrap_err();
        assert!(error.contains("line 2") && error.contains("colour"), "{error}");
        assert!(parse("[theme]\nfont = \"x\"\n").is_err());
    }

    #[test]
    fn games_and_choices_are_read() {
        let config = parse(
            "on_launch = \"keep\"\nfind = [\"steam\"]\n[[game]]\nname = \"Sky Racer\"\ncommand = \"sky-racer\"\nlabel = \"mine\"\n",
        )
        .unwrap();
        assert_eq!(config.on_launch, OnLaunch::Keep);
        assert_eq!(config.find, [Source::Steam]);
        assert!(parse("find = [\"origin\"]").is_err());
        assert_eq!(config.games[0].name, "Sky Racer");
        assert!(config.games[0].args.is_empty());
    }

    #[test]
    fn mistakes_name_the_line() {
        let error = parse("hotkey = \"Ctrl+Alt+H\"\non_launch = \"later\"\n").unwrap_err();
        assert!(error.starts_with("Settings, line 2:"), "{error}");
        // A misspelled setting is pointed at where its line starts.
        let error = parse("hotkey = \"Ctrl+Alt+H\"\nfavorites = []\n").unwrap_err();
        assert!(error.starts_with("Settings, line 2:"), "{error}");
        assert!(parse("[[game]]\nname = \"x\"\n").is_err());
    }

    #[test]
    fn edits_keep_comments_and_read_back() {
        let mut doc: DocumentMut = DEFAULT.parse().unwrap();
        add_name(&mut doc, "favourites", "Celeste");
        add_name(&mut doc, "favourites", "celeste");
        add_name(&mut doc, "hide", "Sober");
        rename(&mut doc, "Counter-Strike 2", "Counter-Strike 2", "CS2");
        rename(&mut doc, "Celeste", "Celeste", "Celeste Classic");
        add_game(&mut doc, "My Game", Path::new("/games/my game/run"), Some(Path::new("/games/my game")));
        let mut inline: DocumentMut = "game = [{ name = \"A\", command = \"a\" }]\n".parse().unwrap();
        add_game(&mut inline, "B", Path::new("b"), None);
        rename(&mut inline, "A", "A", "Z");
        let names: Vec<_> = parse(&inline.to_string()).unwrap().games.into_iter().map(|game| game.name).collect();
        assert_eq!(names, ["Z", "B"]);
        rename(&mut doc, "My Game", "My Game", "Mine");
        remove_name(&mut doc, "hide", "SOBER");
        let text = doc.to_string();
        assert!(text.contains("# Games shown at the top of the list, by name."), "{text}");
        let config = parse(&text).unwrap();
        assert_eq!(config.favourites, ["Celeste Classic"]);
        assert!(config.hide.is_empty());
        assert_eq!(config.rename.get("Counter-Strike 2").map(String::as_str), Some("CS2"));
        assert_eq!(config.rename.get("Celeste").map(String::as_str), Some("Celeste Classic"));
        assert_eq!(config.games[0].name, "Mine");
        assert_eq!(config.games[0].dir.as_deref(), Some("/games/my game"));
        assert!(!config.rename.contains_key("My Game"));
    }

    #[test]
    fn old_settings_get_the_ports_finder() {
        let dir = std::env::temp_dir().join(format!("hanami-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(&path, "# mine\nfind = [\"steam\", \"heroic\", \"lutris\", \"apps\", \"epic\", \"gog\"]\n")
            .unwrap();
        assert_eq!(load(&path).unwrap().find, Source::ALL);
        assert!(std::fs::read_to_string(&path).unwrap().starts_with("# mine\n"));
        assert_eq!(parse(&std::fs::read_to_string(&path).unwrap()).unwrap().find, Source::ALL);
        std::fs::write(&path, "find = [\"steam\"]\n").unwrap();
        assert_eq!(load(&path).unwrap().find, [Source::Steam]);
        // Taking ports out again is respected.
        std::fs::write(
            &path,
            "# no ports, please\nfind = [\"steam\", \"heroic\", \"lutris\", \"apps\", \"epic\", \"gog\"]\n",
        )
        .unwrap();
        assert!(!load(&path).unwrap().find.contains(&Source::Ports));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn settings_of_0_2_get_the_prism_finder_once() {
        let dir = std::env::temp_dir().join(format!("hanami-config-prism-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        let old = "# mine\nfind = [\"steam\", \"heroic\", \"lutris\", \"apps\", \"epic\", \"gog\", \"ports\"]\n";
        std::fs::write(&path, old).unwrap();
        assert_eq!(load(&path).unwrap().find, Source::ALL);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("# mine\n"), "{text}");
        assert_eq!(parse(&text).unwrap().find, Source::ALL);
        // Taking prism out again is respected: the note names it.
        let without = text.replace(", \"prism\"", "");
        std::fs::write(&path, &without).unwrap();
        assert!(!load(&path).unwrap().find.contains(&Source::Prism));
        // Settings of 0.1 get both.
        std::fs::write(&path, "find = [\"steam\", \"heroic\", \"lutris\", \"apps\", \"epic\", \"gog\"]\n").unwrap();
        assert_eq!(load(&path).unwrap().find, Source::ALL);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_settings_file_stays_a_link() {
        let dir = std::env::temp_dir().join(format!("hanami-config-link-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("dotfiles")).unwrap();
        let (real, link) = (dir.join("dotfiles/config.toml"), dir.join("config.toml"));
        std::fs::write(&real, "# mine\n").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        edit(&link, |doc| add_name(doc, "favourites", "Celeste")).unwrap();
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(parse(&std::fs::read_to_string(&real).unwrap()).unwrap().favourites, ["Celeste"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn home_is_expanded_only_at_the_start() {
        let home = dirs::home_dir().unwrap();
        assert_eq!(expand_home("~/a/b"), home.join("a/b"));
        assert_eq!(expand_home("/usr/bin/x"), PathBuf::from("/usr/bin/x"));
        assert_eq!(expand_home("a~/b"), PathBuf::from("a~/b"));
        assert_eq!(expand_home("~\\a"), home.join("a"));
    }
}
