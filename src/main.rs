#![windows_subsystem = "windows"]

mod anim;
mod app;
mod bubble;
mod gfx;
mod glyph;
mod i18n;
mod icon;
mod install;
mod log;
mod platform;
mod policy;
mod reg;
mod setup;
mod task;
mod ui;

use install::Token;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--install") {
        // `--install --silent on|off`, started by setup through runas.
        let silent = args.windows(2).find(|w| w[0] == "--silent").is_none_or(|w| w[1] != "off");
        std::process::exit(install::install(silent));
    }
    launch();
}

/// Opening the app never prompts once it is installed: a running tray shows its panel,
/// the installed copy starts through its task, and only a new or newer copy shows setup.
fn launch() {
    if app::summon_running() {
        return;
    }
    let mine = install::is_installed_copy();
    if mine && install::token_kind() == Token::Elevated {
        let _ = app::run();
        return;
    }
    let installed = task::exists();
    if installed && (mine || install::installed_matches_me()) && task::run().is_ok() {
        return;
    }
    let _ = setup::run(installed);
}
