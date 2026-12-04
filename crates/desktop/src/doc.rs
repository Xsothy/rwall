//! The settings file as an editable document (keeps its comments), the scenes in it, and the
//! prompts for making pictures. Shared by the egui settings window and the rwall-settings app.
use toml_edit::{DocumentMut, Item, Table};

// ---------------- reading / writing the document ----------------

pub fn get<'a>(doc: &'a DocumentMut, path: &[&str]) -> Option<&'a Item> {
    let mut item = doc.as_item();
    for k in path {
        item = item.get(k)?;
    }
    Some(item).filter(|i| !i.is_none())
}

pub fn get_f(doc: &DocumentMut, path: &[&str]) -> Option<f64> {
    get(doc, path).and_then(|i| i.as_float().or(i.as_integer().map(|v| v as f64)))
}

pub fn get_s(doc: &DocumentMut, path: &[&str]) -> Option<String> {
    get(doc, path).and_then(|i| i.as_str()).map(str::to_string)
}

pub fn get_b(doc: &DocumentMut, path: &[&str]) -> Option<bool> {
    get(doc, path).and_then(|i| i.as_bool())
}

/// The table holding `path`'s last key, created (as a [section]) if missing.
pub fn parent_mut<'a>(doc: &'a mut DocumentMut, path: &[&str]) -> &'a mut Table {
    let mut t = doc.as_table_mut();
    for k in &path[..path.len() - 1] {
        let implicit = || {
            let mut t = Table::new();
            t.set_implicit(true);
            Item::Table(t)
        };
        let item = t.entry(k).or_insert_with(implicit);
        if !item.is_table() {
            *item = implicit();
        }
        t = item.as_table_mut().unwrap();
    }
    t
}

/// The text before a key or a [section]: blank lines and comment lines.
fn text_above(d: &toml_edit::Decor) -> String {
    d.prefix().and_then(|r| r.as_str()).unwrap_or("").to_string()
}

/// Write a value, keeping the comment that followed the old one and the lines above it.
pub fn set(doc: &mut DocumentMut, path: &[&str], v: impl Into<toml_edit::Value>) {
    let key = path[path.len() - 1];
    let t = parent_mut(doc, path);
    let mut v: toml_edit::Value = v.into();
    match t.get_mut(key) {
        // replace only the value: re-inserting the key would drop the lines above it
        Some(item) if item.is_value() => {
            *v.decor_mut() = item.as_value().unwrap().decor().clone();
            *item = Item::Value(v);
        }
        _ => {
            t.insert(key, Item::Value(v));
        }
    }
}

/// Remove a value (back to the default). The blank lines and comments above it stay: they
/// move onto the next value.
pub fn unset(doc: &mut DocumentMut, path: &[&str]) {
    let key = path[path.len() - 1];
    let mut item = doc.as_item_mut();
    for k in &path[..path.len() - 1] {
        match item.get_mut(k) {
            Some(i) => item = i,
            None => return,
        }
    }
    if let Some(t) = item.as_table_like_mut() {
        let above = t.key(key).map(|k| text_above(k.leaf_decor())).unwrap_or_default();
        let next = t.iter().map(|(k, _)| k).skip_while(|k| *k != key).nth(1).map(str::to_string);
        if t.remove(key).is_none() || above.is_empty() {
            return;
        }
        if let Some(next) = next.filter(|n| t.get(n).is_some_and(|i| i.is_value())) {
            if let Some(mut k) = t.key_mut(&next) {
                let d = k.leaf_decor_mut();
                let merged = above + &text_above(d);
                d.set_prefix(merged);
            }
        }
    }
}

/// Every [section] in the file with where it is, to find the one after a removed section.
fn sections(t: &Table, path: &mut Vec<String>, out: &mut Vec<(usize, Vec<String>)>) {
    for (k, item) in t.iter() {
        if let Some(sub) = item.as_table() {
            path.push(k.to_string());
            if let (Some(pos), false) = (sub.position(), sub.is_implicit()) {
                out.push((pos, path.clone()));
            }
            sections(sub, path, out);
            path.pop();
        }
    }
}

/// Comments that sat above a removed [section] stay where they were in the file: above the
/// section that now follows, or at the end of the file.
fn keep_text_of_removed_section(doc: &mut DocumentMut, removed: &Table) {
    let text = text_above(removed.decor());
    let Some(pos) = removed.position() else { return };
    if !text.contains('#') {
        return; // only blank lines: the next section has its own
    }
    let mut all = Vec::new();
    sections(doc.as_table(), &mut Vec::new(), &mut all);
    match all.into_iter().filter(|(p, _)| *p > pos).min_by_key(|(p, _)| *p) {
        Some((_, path)) => {
            let mut t = doc.as_table_mut();
            for k in &path {
                t = t.get_mut(k).and_then(Item::as_table_mut).expect("found above");
            }
            let merged = text + &text_above(t.decor());
            t.decor_mut().set_prefix(merged);
        }
        None => {
            let end = doc.trailing().as_str().unwrap_or("").to_string();
            doc.set_trailing(text + &end);
        }
    }
}

pub fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

// ---------------- settings files from older versions ----------------

/// The bundled scene's mask, relative to the settings file (shipped since 0.7.0).
pub const RETRO_MASK: &str = r"default-pictures\retro-mask.png";

/// Bring a settings file from an older rwall up to date. Runs once per file: it stamps
/// `version`, so what you change afterwards (removing a mask, say) stays as you left it.
/// `dir` is the settings file's folder. Returns what changed (empty: nothing to do).
pub fn upgrade(doc: &mut DocumentMut, dir: &std::path::Path) -> Vec<String> {
    let mut changes = Vec::new();
    if get(doc, &["version"]).is_some() {
        return changes;
    }
    // 0.7.0: the bundled Retro scene comes with a mask, so its ponds and trees move. Updating
    // keeps your settings file, which had none
    let mask_here = dir.join(RETRO_MASK.replace('\\', "/")).exists();
    let bundled_day = |t: &[&str]| get_s(doc, &[t, &["day"]].concat()).is_some_and(|d| d.replace('/', "\\").ends_with(r"default-pictures\retro-day.jpg"));
    let mut targets: Vec<Vec<&str>> = Vec::new();
    if get(doc, &["scenes", "Retro"]).is_some() {
        targets.push(vec!["scenes", "Retro"]);
    } else if scene_names(doc).is_empty() && bundled_day(&["images"]) {
        targets.push(vec!["images"]); // from before scenes: the bundled pictures in [images]
    }
    for t in targets {
        if mask_here && get(doc, &[t.as_slice(), &["mask"]].concat()).is_none() {
            let v: toml_edit::Value = format!("'{RETRO_MASK}'").parse().unwrap();
            set(doc, &[t.as_slice(), &["mask"]].concat(), v);
            changes.push(format!("[{}] got the bundled mask", t.join(".")));
        }
    }
    // 0.7.0: [widget] corner places the weather panel (top-right unless you pick another). The
    // old `position` line had stopped doing anything; what it says becomes the corner
    if let Some(p) = get_s(doc, &["widget", "position"]) {
        unset(doc, &["widget", "position"]);
        let p = p.trim().to_ascii_lowercase().replace([' ', '_'], "-");
        if get(doc, &["widget", "corner"]).is_none() && crate::config::CORNERS.contains(&p.as_str()) {
            set(doc, &["widget", "corner"], p.clone());
        }
        changes.push(format!("[widget] position \"{p}\" became corner"));
    }
    let mut v = toml_edit::Value::from(env!("CARGO_PKG_VERSION"));
    v.decor_mut().set_suffix("   # rwall version that last updated this file");
    doc.as_table_mut().insert("version", Item::Value(v));
    changes.push(format!("stamped version {}", env!("CARGO_PKG_VERSION")));
    changes
}

// ---------------- scenes: several sets of 4 pictures ----------------

pub fn keys(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

pub fn scene_names(doc: &DocumentMut) -> Vec<String> {
    get(doc, &["scenes"]).and_then(|i| i.as_table_like()).map_or(Vec::new(), |t| t.iter().map(|(k, _)| k.to_string()).collect())
}

/// The scene being shown, if it exists.
pub fn active_scene(doc: &DocumentMut) -> Option<String> {
    let name = get_s(doc, &["images", "scene"])?;
    scene_names(doc).contains(&name).then_some(name)
}

pub fn scenes_mut(doc: &mut DocumentMut) -> &mut Table {
    parent_mut(doc, &["scenes", "_"])
}

pub fn unique_name(doc: &DocumentMut, base: &str) -> String {
    let names = scene_names(doc);
    if !names.iter().any(|n| n == base) {
        return base.to_string();
    }
    (2..).map(|i| format!("{base} {i}")).find(|n| !names.contains(n)).unwrap()
}

pub const PICTURE_KEYS: [&str; 5] = ["night", "dawn", "day", "dusk", "idea"];

/// Add an empty scene and show it. The first time, the pictures you already had become a
/// scene of their own ("My pictures"), so nothing is lost.
pub fn new_scene(doc: &mut DocumentMut) -> String {
    if scene_names(doc).is_empty() {
        let mut mine = Table::new();
        for k in PICTURE_KEYS {
            if let Some(v) = get(doc, &["images", k]).and_then(|i| i.as_value()).cloned() {
                mine.insert(k, Item::Value(v));
                unset(doc, &["images", k]);
            }
        }
        if !mine.is_empty() {
            scenes_mut(doc).insert("My pictures", Item::Table(mine));
        }
    }
    let name = unique_name(doc, &format!("Scene {}", scene_names(doc).len() + 1));
    scenes_mut(doc).insert(&name, Item::Table(Table::new()));
    set(doc, &["images", "scene"], name.clone());
    name
}

pub fn duplicate_scene(doc: &mut DocumentMut, name: &str) -> Option<String> {
    let item = get(doc, &["scenes", name])?.clone();
    let copy = unique_name(doc, &format!("{name} copy"));
    scenes_mut(doc).insert(&copy, item);
    set(doc, &["images", "scene"], copy.clone());
    Some(copy)
}

pub fn rename_scene(doc: &mut DocumentMut, old: &str, new: &str) -> Result<(), String> {
    let new = new.trim();
    if new.is_empty() {
        return Err("A scene needs a name".into());
    }
    if new == old {
        return Ok(());
    }
    if scene_names(doc).iter().any(|n| n == new) {
        return Err(format!("There's already a scene called \u{201C}{new}\u{201D}"));
    }
    // rebuilt in the same order, so the scene keeps its place in the list
    let t = scenes_mut(doc);
    if !t.contains_key(old) {
        return Err("That scene is gone".into());
    }
    let all: Vec<(String, Item)> = t.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    t.clear();
    for (k, v) in all {
        t.insert(if k == old { new } else { &k }, v);
    }
    if get_s(doc, &["images", "scene"]).as_deref() == Some(old) {
        set(doc, &["images", "scene"], new);
    }
    Ok(())
}

/// Remove a scene (its picture files stay on disk). If it was shown, show the one next to it
/// in the list (the one after it, or before it if it was the last). Comments above it stay.
pub fn delete_scene(doc: &mut DocumentMut, name: &str) {
    let at = scene_names(doc).iter().position(|n| n == name);
    let removed = scenes_mut(doc).remove(name);
    if let Some(Item::Table(t)) = &removed {
        keep_text_of_removed_section(doc, t);
    }
    if get_s(doc, &["images", "scene"]).as_deref() == Some(name) {
        let left = scene_names(doc);
        match at.and_then(|i| left.get(i.min(left.len().saturating_sub(1)))).or(left.first()) {
            Some(next) => set(doc, &["images", "scene"], next.clone()),
            None => unset(doc, &["images", "scene"]),
        }
    }
}

/// Scene used in the prompts until you describe your own. No art style on purpose: add one
/// (pixel art, watercolour...) to your own scene if you want it.
pub const DEFAULT_IDEA: &str = "a cosy cottage in a forest clearing with two small ponds, a stone path and a little waterfall";

/// The four parts of the day: what changes in the light, for an image generator. Described
/// as light on the ground, not as a sky: the pictures are seen from above with no sky, which
/// looks best with the moving cloud shadows (and a generator asked for a sky adds one).
pub const TIMES: [&str; 4] = [
    "at bright midday: warm natural sunlight from high above, vivid colours, crisp short shadows, clean unobstructed water surface, well-separated tree crowns, and sharp architectural and foliage edges",
    "at dawn: low, soft rose-gold and peach sunrise light from the side casting long gentle cool-violet shadows, subtle warm shimmer on the water surface, and soft pale-gold morning glow while keeping all architectural details and foliage crisp. Do not obscure structures with thick fog, and do not add characters or particles",
    "at dusk: deep warm amber-orange sunset light transitioning into rich violet-purple shadows, long warm highlights across foliage, stone, roofs, and water, with any lanterns, crystals, or windows beginning to glow warm gold. Do not add characters, extra clouds, or particles",
    "at night: deep, crisp indigo-blue moonlight with cool silver-blue highlights on foliage, roofs, and stone; make every window, doorway, lantern, or crystal glow warm golden-amber with soft pools of light on nearby stone and water while keeping shadows dark and clean. Do not add characters, mist clouds, fireflies, or falling particles",
];

/// Camera for every prompt: from above, nothing but the scene.
pub const VIEW: &str = "seen from a high top-down isometric angle, the ground filling the whole picture, no sky and no horizon visible";

#[cfg(test)]
mod edit_tests {
    use super::*;

    const FILE: &str = "# rwall\nversion = 1\n\nfps = 30                     # biggest GPU lever\nrender_scale = 1.0\n\n[images]\nscene = \"B\"\n\n# Your own presets:\n# [presets.mine]\n\n# The scene that comes with rwall\n[scenes.A]\nday = \"a.jpg\"\n\n[scenes.B]\nday = \"b.jpg\"\n\n[scenes.C]\nday = \"c.jpg\"\n";

    fn doc() -> DocumentMut {
        FILE.parse().unwrap()
    }

    #[test]
    fn a_change_keeps_the_lines_above_and_the_comment_after() {
        let mut d = doc();
        set(&mut d, &["fps"], 24);
        assert_eq!(d.to_string(), FILE.replace("fps = 30 ", "fps = 24 "));
    }

    #[test]
    fn a_reset_keeps_the_lines_above() {
        let mut d = doc();
        unset(&mut d, &["fps"]);
        let s = d.to_string();
        assert!(!s.contains("fps"), "{s}");
        assert!(s.contains("version = 1\n\nrender_scale = 1.0\n"), "the blank line stays:\n{s}");
    }

    #[test]
    fn deleting_a_scene_keeps_the_comments_above_it() {
        let mut d = doc();
        delete_scene(&mut d, "A");
        let s = d.to_string();
        assert!(!s.contains("[scenes.A]") && !s.contains("a.jpg"), "{s}");
        assert!(s.contains("# Your own presets:\n# [presets.mine]\n\n# The scene that comes with rwall\n\n[scenes.B]"), "{s}");
        // the last scene: its comments go to the end of the file
        let mut d: DocumentMut = "[scenes.A]\nday = \"a.jpg\"\n\n# about C\n[scenes.C]\nday = \"c.jpg\"\n".parse().unwrap();
        delete_scene(&mut d, "C");
        assert!(d.to_string().ends_with("# about C\n"), "{d}");
    }

    #[test]
    fn deleting_the_shown_scene_shows_the_one_next_to_it() {
        let mut d = doc();
        delete_scene(&mut d, "B");
        assert_eq!(get_s(&d, &["images", "scene"]).as_deref(), Some("C"), "the one after it");
        delete_scene(&mut d, "C");
        assert_eq!(get_s(&d, &["images", "scene"]).as_deref(), Some("A"), "the last one: the one before it");
        delete_scene(&mut d, "A");
        assert_eq!(get_s(&d, &["images", "scene"]), None);
    }

    #[test]
    fn a_renamed_scene_keeps_its_place_and_comments() {
        let mut d = doc();
        rename_scene(&mut d, "A", "First").unwrap();
        assert_eq!(scene_names(&d), ["First", "B", "C"]);
        let s = d.to_string();
        assert!(s.contains("# The scene that comes with rwall\n[scenes.First]\nday = \"a.jpg\""), "{s}");
    }

    #[test]
    fn deleting_another_scene_keeps_the_shown_one() {
        let mut d = doc();
        delete_scene(&mut d, "A");
        assert_eq!(get_s(&d, &["images", "scene"]).as_deref(), Some("B"));
    }
}

#[cfg(test)]
mod upgrade_tests {
    use super::*;

    fn dir_with_mask(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("rwall-upgrade-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("default-pictures")).unwrap();
        std::fs::write(dir.join("default-pictures").join("retro-mask.png"), b"png").unwrap();
        dir
    }

    /// A 0.6 settings file: the Retro scene gets the bundled mask, comments stay, and it
    /// happens once, so removing the mask afterwards sticks.
    #[test]
    fn an_old_retro_scene_gets_its_mask_once() {
        let dir = dir_with_mask("old");
        let old = "preset = \"fireflies\"\n\n[images]\nscene = \"Retro\"   # shown\n\n# the bundled scene\n[scenes.Retro]\nday = 'C:\\pics\\my-day.png'\nnight = 'default-pictures\\retro-night.jpg'\n\n[scenes.Mine]\nday = 'x.png'\n";
        let mut d: DocumentMut = old.parse().unwrap();
        let changes = upgrade(&mut d, &dir);
        assert_eq!(changes.len(), 2, "{changes:?}");
        assert_eq!(get_s(&d, &["scenes", "Retro", "mask"]).as_deref(), Some(RETRO_MASK));
        assert!(get(&d, &["scenes", "Mine", "mask"]).is_none(), "your own scenes are left alone");
        let text = d.to_string();
        assert!(text.contains("# the bundled scene") && text.contains("# shown"), "{text}");
        assert!(text.contains(r"mask = 'default-pictures\retro-mask.png'"), "{text}");
        // the wallpaper reads it as the shipped file next to the settings
        let p = dir.join("wallpaper.toml");
        std::fs::write(&p, &text).unwrap();
        assert_eq!(crate::config::load(&p, None).unwrap().images.mask.unwrap(), dir.join(RETRO_MASK));
        // Remove in Settings, start again: it stays removed
        unset(&mut d, &["scenes", "Retro", "mask"]);
        assert!(upgrade(&mut d, &dir).is_empty());
        assert!(get(&d, &["scenes", "Retro", "mask"]).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The weather panel sits top-right unless you pick another corner; an old `position`
    /// line (which had stopped doing anything) becomes the corner.
    #[test]
    fn the_old_position_line_becomes_the_corner() {
        let dir = dir_with_mask("corner");
        let p = dir.join("wallpaper.toml");
        let corner = |d: &DocumentMut| {
            std::fs::write(&p, d.to_string()).unwrap();
            crate::config::load(&p, None).unwrap().widget.corner
        };
        let mut d: DocumentMut = "[widget]\nenabled = true\nmargin = 32\n".parse().unwrap();
        assert_eq!(corner(&d), "top-right", "the default");
        let mut d2: DocumentMut = "[widget]\nenabled = true\nposition = \"bottom-left\"   # top-left | top-right\nmargin = 32\n".parse().unwrap();
        upgrade(&mut d2, &dir);
        assert!(get(&d2, &["widget", "position"]).is_none());
        assert_eq!(corner(&d2), "bottom-left");
        set(&mut d, &["widget", "corner"], "Top left");
        assert_eq!(corner(&d), "top-left");
        set(&mut d, &["widget", "corner"], "middle");
        assert_eq!(corner(&d), "top-right", "unknown = the default");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Your own mask is kept; without the shipped file nothing is added; pictures from before
    /// scenes get it in [images].
    #[test]
    fn upgrade_keeps_your_mask() {
        let dir = dir_with_mask("keep");
        let mut d: DocumentMut = "[scenes.Retro]\nmask = 'C:\\mine.png'\n".parse().unwrap();
        upgrade(&mut d, &dir);
        assert_eq!(get_s(&d, &["scenes", "Retro", "mask"]).as_deref(), Some(r"C:\mine.png"));
        let mut d: DocumentMut = "[scenes.Retro]\nday = 'a.png'\n".parse().unwrap();
        upgrade(&mut d, &std::env::temp_dir().join("rwall-no-such-dir"));
        assert!(get(&d, &["scenes", "Retro", "mask"]).is_none());
        let mut d: DocumentMut = "[images]\nday = 'default-pictures\\retro-day.jpg'\n".parse().unwrap();
        upgrade(&mut d, &dir);
        assert_eq!(get_s(&d, &["images", "mask"]).as_deref(), Some(RETRO_MASK));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Day (0) from the idea alone; dawn (1), dusk (2) and night (3) as "same scene as the reference image".
pub fn prompt_for(idea: &str, time: usize) -> String {
    let style = "wide 16:9 desktop wallpaper, 3840x2160, highly detailed, no text, no watermark";
    if time == 0 {
        format!(
            "{idea}, {VIEW}, {}. No characters, no animals, no smoke, no fog or mist, no falling particles, no motion blur, no depth-of-field blur. {style}.",
            TIMES[0]
        )
    } else {
        format!(
            "Pixel-locked time-of-day relighting of the exact reference image — {idea} — {}. Keep the exact camera angle, framing, and every tree, leaf, rock, ripple, roof, and building in the exact same pixel position — change ONLY the lighting and colours. {style}.",
            TIMES[time]
        )
    }
}
