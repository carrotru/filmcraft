//! Podcast teaching mode: every menu item still shows where Premiere has it, but only the ones on
//! the allowlist (`podcast-allowlist.txt`) can be used. The rest are greyed out, and their
//! shortcuts, context-menu entries and workspace tabs do nothing.
//!
//! The list compiled in can be replaced without rebuilding by a `podcast-allowlist.txt` beside
//! the executable. `FILMCRAFT_FULL=1` turns the mode off.
//!
//! Only ids that appear in the menu bar are restricted. Commands that never appear there (tools,
//! J/K/L playback, multicam angle keys, the app's own internal calls) are left alone, so
//! nothing the allowed features rely on is cut off.

use std::collections::HashSet;
use std::sync::OnceLock;

const DEFAULT_LIST: &str = include_str!("podcast-allowlist.txt");
const FILE_NAME: &str = "podcast-allowlist.txt";

/// Status-bar text shown when a disabled feature is chosen.
pub const BLOCKED_STATUS: &str = "Podcast 教學版：這個功能已關閉";

struct Rules {
    on: bool,
    exact: HashSet<String>,
    prefixes: Vec<String>,
}

impl Rules {
    fn parse(text: &str, on: bool) -> Self {
        let mut exact = HashSet::new();
        let mut prefixes = Vec::new();
        for line in text.lines() {
            let id = line.split('#').next().unwrap_or("").trim();
            if id.is_empty() {
                continue;
            }
            match id.strip_suffix('*') {
                Some(p) => prefixes.push(p.to_string()),
                None => {
                    exact.insert(id.to_string());
                }
            }
        }
        Rules { on, exact, prefixes }
    }

    fn allows(&self, id: &str) -> bool {
        self.exact.contains(id) || self.prefixes.iter().any(|p| id.starts_with(p.as_str()))
    }
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let on = !std::env::var("FILMCRAFT_FULL").is_ok_and(|v| !v.is_empty() && v != "0");
        let beside_exe = std::env::current_exe().ok().and_then(|exe| std::fs::read_to_string(exe.with_file_name(FILE_NAME)).ok());
        Rules::parse(beside_exe.as_deref().unwrap_or(DEFAULT_LIST), on)
    })
}

/// Every id the menu bar can show, as it ships.
fn menu_ids() -> &'static HashSet<String> {
    static IDS: OnceLock<HashSet<String>> = OnceLock::new();
    IDS.get_or_init(|| crate::menus::default_menu_items().into_iter().map(|it| it.id).collect())
}

/// Whether `id` is a menu command (including the dynamic recent-project and workspace entries).
fn is_menu_id(id: &str) -> bool {
    id.starts_with("window.workspace.") || id.starts_with("file.openRecent.") || menu_ids().contains(id)
}

/// Whether the teaching build is on (it is unless `FILMCRAFT_FULL` is set).
pub fn active() -> bool {
    rules().on
}

/// Whether teaching mode keeps the user from running `id`.
pub fn blocked(id: &str) -> bool {
    let r = rules();
    r.on && is_menu_id(id) && !r.allows(id)
}

/// Grey out the menu entries teaching mode does not allow.
pub fn apply(items: &mut [crate::menus::MenuItem]) {
    for it in items {
        if blocked(&it.id) {
            it.enabled = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_list_parses_and_names_real_commands() {
        let r = Rules::parse(DEFAULT_LIST, true);
        assert!(r.allows("clip.createMulticam"));
        assert!(r.allows("app.language.chinese"));
        assert!(r.allows("file.openRecent.3"));
        assert!(!r.allows("window.workspace.color"));
        let ids = menu_ids();
        for id in &r.exact {
            assert!(is_menu_id(id), "{id} in podcast-allowlist.txt is not a menu command");
        }
        assert!(ids.contains("window.panel.LumetriColor"));
    }

    #[test]
    fn non_menu_commands_are_never_blocked() {
        assert!(!is_menu_id("multicam.switchAngle"));
        assert!(!is_menu_id("project.selectAll"));
    }
}
