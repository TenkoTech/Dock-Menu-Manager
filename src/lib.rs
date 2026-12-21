//! Arrange the Dock Menu Manager: where its menu list tab sits, how the list groups menus, the details and tools on each menu row,
//! which properties each menu's tab shows and in what order, whether they sit above or below its item tree, and the item tree's details.
//! Tenko draws every menu, item and control from its own records, saves each property as it changes and keeps Enabled on every menu.
//! The shortcuts only move among the open tabs. Changing the layout never reads, saves or reloads a menu.
use serde_json::{json, Value};
use tenko_layout_sdk::bindings;

// Action, short caption and public icon. An empty icon keeps Tenko's glyph.
// Edit the last two values or reorder the layout below. Actions stay local.
const BUTTONS: &[(&str, &str, &str)] = &[
    ("configs", "Menu list", "sliders"),
    ("previous", "Previous", "chevron-left"),
    ("next", "Next", "chevron-right"),
    ("ring", "Ring", "refresh"),
    ("linear", "Linear", "more"),
];

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "type" => &["ring", "linear", "configs"],
        "all" => &["previous", "next", "ring", "linear", "configs"],
        _ => &["configs", "previous", "next"],
    }
}

// The Dock Menu Manager. Tenko fills every row, item and field from its own records and saves each change.
struct View {
    // "menus" (the menu list on the pinned Dock Menu Manager tab), "properties" (each menu's settings) and "items"
    // (each menu's item tree), each once. The pinned tab comes after every menu's tab when "menus" follows both
    // others, otherwise first. Each menu's tab stacks "properties" and "items" in this order. The open tab never changes.
    sections: [&'static str; 3],
    // Menu list grouping, outermost first: "folder" (Tenko's own), "kind" (linear, ring or launcher) or "state"
    // (enabled first). At most two, each once. Grouping only orders the menus: every menu stays, and its Enabled
    // switch always reaches that menu.
    groups: &'static [&'static str],
    // Details on each menu row after its name, in order: "path", "kind", "placement", "display" and "hotkey", each at
    // most once. Tenko keeps its own column titles. A caption that differs follows Tenko's title in the header's
    // tooltip: up to 36 characters, starting with a letter or digit.
    menus: &'static [(&'static str, &'static str)],
    // Each menu row's tools after its details, in order: "enable" (the Enabled switch, required) and "open" (that
    // menu's tab, optional).
    menu_tools: &'static [&'static str],
    // Each menu's properties, in order, each with a caption. "name", "placement", "edge" (Edge or Corner), "kind"
    // (Type), "display" and "hotkey" are required; "expand" and "ring-icon" are optional. A property left out is not
    // shown and keeps its saved value. Tenko keeps its labels (a different caption shows in the tooltip), saves each
    // property as it changes and still shows Edge, Hotkey and Ring Icon only where they apply.
    properties: &'static [(&'static str, &'static str)],
    // Each menu's item tree details after the name, in order: "icon", "action" (Tenko's Type column) and "details",
    // each at most once. A menu with an item that would not run always shows why: without "action" and "details"
    // Tenko adds its Type column.
    items: &'static [(&'static str, &'static str)],
}

// Tenko's own screen: the menu list by folder with each path and its Enabled switch, then each menu's properties
// in Tenko's order above its item tree.
const BROWSE: View = View {
    sections: ["menus", "properties", "items"],
    groups: &["folder"],
    menus: &[("path", "Path")],
    menu_tools: &["enable"],
    properties: &[
        ("name", "Name"), ("placement", "Placement"), ("edge", "Edge"), ("kind", "Type"),
        ("display", "Display"), ("expand", "Expand"), ("hotkey", "Hotkey"), ("ring-icon", "Ring Icon"),
    ],
    items: &[("icon", "Icon"), ("action", "Type"), ("details", "Details")],
};

// Menus of each type together, then by folder, led by their type, display and hotkey, with Open on each menu.
// Type and Display lead each menu's properties, and the item tree leads with each item's type.
const TYPE: View = View {
    sections: ["menus", "properties", "items"],
    groups: &["kind", "folder"],
    menus: &[("kind", "Type"), ("display", "Display"), ("hotkey", "Hotkey"), ("path", "Path")],
    menu_tools: &["open", "enable"],
    properties: &[
        ("kind", "Type"), ("display", "Display"), ("hotkey", "Hotkey"), ("name", "Name"),
        ("placement", "Placement"), ("edge", "Edge"), ("ring-icon", "Ring Icon"), ("expand", "Expand"),
    ],
    items: &[("action", "Type"), ("icon", "Icon"), ("details", "Details")],
};

// Every menu detail, menus by folder with the enabled ones first, and Open after Enabled.
const ALL: View = View {
    sections: ["menus", "properties", "items"],
    groups: &["folder", "state"],
    menus: &[("path", "Path"), ("kind", "Type"), ("placement", "Placement"), ("display", "Display"), ("hotkey", "Hotkey")],
    menu_tools: &["enable", "open"],
    properties: &[
        ("name", "Name"), ("placement", "Placement"), ("edge", "Edge"), ("kind", "Type"),
        ("display", "Display"), ("expand", "Expand"), ("hotkey", "Hotkey"), ("ring-icon", "Ring Icon"),
    ],
    items: &[("icon", "Icon"), ("action", "Type"), ("details", "Details")],
};

fn view(layout: &str) -> &'static View {
    match layout {
        "type" => &TYPE,
        "all" => &ALL,
        _ => &BROWSE,
    }
}

// Row tool, short caption and public icon. Empty values keep Tenko's description and glyph.
// A caption adds to Tenko's description in the tooltip. An icon needs a caption: "eye" or "check-circle" for enable,
// drawn before Enabled or Disabled, and "chevron-right", "edit" or "sliders" for open, drawn in place of Tenko's arrow.
const ROW_TOOLS: &[(&str, &str, &str)] = &[("enable", "", ""), ("open", "", "")];

// The shortcut row above the manager. Tenko binds each action to the matching
// local command and adds its description to the tooltip.
fn toolbar(settings: &Value) -> Result<Vec<Value>, String> {
    let layout = tools(settings["layout"].as_str().unwrap_or_default());
    let first = settings["first"].as_str().filter(|key| BUTTONS.iter().any(|b| b.0 == *key));
    let style = settings["toolbar"].as_str().unwrap_or_default();
    let count = if style == "compact" { 2 } else { BUTTONS.len() };
    let mut nodes = vec![json!({"id":"tools","kind":"row","parent":null,"props":{"wrap":true}})];
    let others = layout.iter().copied().filter(|key| Some(*key) != first);
    for id in first.into_iter().chain(others).take(count) {
        let &(_, caption, icon) = BUTTONS.iter().find(|b| b.0 == id).ok_or("Unknown shortcut")?;
        let mut button = json!({"action":id, "label":id, "size":"compact"});
        if style != "system" {
            button["iconOnly"] = json!(true);
            button["label"] = json!(caption);
            if !icon.is_empty() { button["icon"] = json!(icon); }
        }
        nodes.push(json!({"id":id, "kind":"button", "parent":"tools", "props":button}));
    }
    Ok(nodes)
}

// Each name is one of `allowed`, and none repeats.
fn known(names: &[&str], allowed: &[&str]) -> bool {
    names.iter().enumerate().all(|(at, name)| allowed.contains(name) && !names[..at].contains(name))
}

// One caption per detail or property, in order: `<parent>.<field>`.
fn captions(nodes: &mut Vec<Value>, parent: &str, cells: &[(&str, &str)]) {
    for &(field, caption) in cells {
        nodes.push(json!({"id":format!("{parent}.{field}"), "kind":"text", "parent":parent, "props":{"text":caption}}));
    }
}

// Declare the manager after the shortcuts: the menu list with its details, grouping and tools, each menu's
// properties and its item tree's details. No menu, path, item, hotkey or other value is sent.
fn declare(nodes: &mut Vec<Value>, view: &View) -> Result<(), String> {
    let names = |cells: &[(&'static str, &'static str)]| cells.iter().map(|cell| cell.0).collect::<Vec<_>>();
    let glyphs: [(&str, &[&str]); 2] = [("enable", &["eye", "check-circle"]), ("open", &["chevron-right", "edit", "sliders"])];
    // A misspelt, repeated or missing name fails the render, so the manager never changes without notice.
    if !known(&view.sections, &["menus", "properties", "items"])
        || view.groups.len() > 2
        || !known(view.groups, &["folder", "kind", "state"])
        || !known(&names(view.menus), &["path", "kind", "placement", "display", "hotkey"])
        || !known(view.menu_tools, &["enable", "open"])
        || !view.menu_tools.contains(&"enable")
        || !known(&names(view.properties), &["name", "placement", "edge", "kind", "display", "expand", "hotkey", "ring-icon"])
        || ["name", "placement", "edge", "kind", "display", "hotkey"].iter().any(|field| !names(view.properties).contains(field))
        || !known(&names(view.items), &["icon", "action", "details"])
        || ROW_TOOLS.iter().any(|&(tool, caption, icon)| !glyphs.iter().any(|&(name, allowed)| {
            name == tool && (icon.is_empty() || (!caption.is_empty() && allowed.contains(&icon)))
        }))
    {
        return Err("Unknown, repeated or missing Dock Menu Manager name".into());
    }
    nodes.push(json!({"id":"view", "kind":"column", "parent":null, "props":{}}));
    for section in view.sections {
        nodes.push(json!({"id":section, "kind":"column", "parent":"view", "props":{}}));
        match section {
            "menus" => {
                // The list's own details lead, then the grouping levels, then the menu row with its tools.
                nodes.push(json!({"id":"menus.columns", "kind":"row", "parent":"menus", "props":{}}));
                captions(nodes, "menus.columns", view.menus);
                for &key in view.groups {
                    nodes.push(json!({"id":format!("menus.by-{key}"), "kind":"row", "parent":"menus", "props":{}}));
                }
                nodes.push(json!({"id":"menus.row", "kind":"row", "parent":"menus", "props":{}}));
                nodes.push(json!({"id":"menus.row.tools", "kind":"row", "parent":"menus.row", "props":{}}));
                for &tool in view.menu_tools {
                    let mut button = json!({"action":tool, "label":tool});
                    if let Some(&(_, caption, icon)) = ROW_TOOLS.iter().find(|b| b.0 == tool && !b.1.is_empty()) {
                        button["iconOnly"] = json!(true);
                        button["label"] = json!(caption);
                        if !icon.is_empty() { button["icon"] = json!(icon); }
                    }
                    nodes.push(json!({"id":format!("menus.row.{tool}"), "kind":"button", "parent":"menus.row.tools", "props":button}));
                }
            }
            // Each menu's form: one caption per visible property, in order. Tenko draws and saves every control.
            "properties" => captions(nodes, "properties", view.properties),
            _ => {
                nodes.push(json!({"id":"items.columns", "kind":"row", "parent":"items", "props":{}}));
                captions(nodes, "items.columns", view.items);
                // The item row stays the last child. Tenko draws every item of each menu.
                nodes.push(json!({"id":"items.row", "kind":"row", "parent":"items", "props":{}}));
            }
        }
    }
    Ok(())
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        let input: Value = serde_json::from_str(&props).map_err(|_| "Invalid panel settings")?;
        // Older desktops get the original buttons.
        if input["panelToolbarVersion"].as_u64() != Some(1) {
            return tenko_layout_sdk::render(&props, tools);
        }
        let settings = &input["settings"];
        let mut nodes = toolbar(settings)?;
        if input["panelViewVersion"].as_u64().is_some_and(|version| version >= 1) {
            declare(&mut nodes, view(settings["layout"].as_str().unwrap_or_default()))?;
        }
        Ok(json!({"version":4, "nodes":nodes}).to_string())
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);
