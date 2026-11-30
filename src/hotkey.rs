use crate::{palette, settings};
use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// The shortcuts registered right now, so a press can be told apart.
struct Active {
    search: Option<Shortcut>,
    open: Option<Shortcut>,
}

static ACTIVE: Mutex<Active> = Mutex::new(Active {
    search: None,
    open: None,
});

pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            let opens = ACTIVE.lock().unwrap().open.map(|s| s.id()) == Some(shortcut.id());
            if opens {
                settings::show(app);
            } else {
                palette::toggle(app);
            }
        })
        .build()
}

fn parse(hotkey: &str) -> Result<Shortcut, String> {
    hotkey
        .parse()
        .map_err(|_| format!("“{hotkey}” isn't a hotkey Bloom understands."))
}

/// An empty open hotkey means it is switched off.
fn parse_optional(hotkey: &str) -> Result<Option<Shortcut>, String> {
    if hotkey.trim().is_empty() {
        Ok(None)
    } else {
        parse(hotkey).map(Some)
    }
}

/// Registers the search hotkey and the hotkey that opens the Bloom window
/// (empty for none), replacing whatever was registered before. If one can't be
/// registered (usually because another app owns it), the `previous` pair is
/// restored. Without a `previous` pair, whatever did register stays, so the
/// search hotkey keeps working when only the other one is taken.
pub fn register(
    app: &AppHandle,
    search: &str,
    open: &str,
    previous: Option<(&str, &str)>,
) -> Result<(), String> {
    let search_key = parse(search)?;
    let open_key = parse_optional(open)?;
    if open_key.is_some_and(|k| k.id() == search_key.id()) {
        return Err("Searching and opening Bloom need different hotkeys.".into());
    }
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let mut taken = None;
    {
        let mut active = ACTIVE.lock().unwrap();
        *active = Active {
            search: None,
            open: None,
        };
        if gs.register(search_key).is_ok() {
            active.search = Some(search_key);
        } else {
            taken = Some(search);
        }
        if let Some(key) = open_key {
            if gs.register(key).is_ok() {
                active.open = Some(key);
            } else {
                taken.get_or_insert(open);
            }
        }
    }
    let Some(taken) = taken else {
        return Ok(());
    };
    if let Some((old_search, old_open)) = previous {
        let _ = register(app, old_search, old_open, None);
    }
    Err(format!(
        "{taken} is already used by another app. Pick a different combination."
    ))
}
