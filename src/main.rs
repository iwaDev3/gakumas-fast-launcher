#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gkmasfl::notice::{Lang, Notice};
use gkmasfl::ui::{self, Choice};

fn main() {
    let result = std::panic::catch_unwind(gkmasfl::launch::run);
    let lang = Lang::current();
    match result {
        Ok(Ok(())) => {}
        Ok(Err(e)) => handle_error(&e, lang),
        Err(_) => {
            gkmasfl::diag::error("panic");
            ui::show(&Notice::panic(lang));
        }
    }
}

fn handle_error(e: &gkmasfl::error::Error, lang: Lang) {
    if ui::show(&e.notice(lang)) != Choice::OpenDgp {
        return;
    }
    let cfg = gkmasfl::config::load().unwrap_or_default();
    if let Err(spawn_err) =
        gkmasfl::spawn::spawn_dgp(cfg.dmm_proxy.as_deref(), cfg.dmm_path.as_deref())
    {
        gkmasfl::diag::error(&format!("open dgp failed: {spawn_err}"));
        ui::show(&spawn_err.notice(lang));
    }
}
