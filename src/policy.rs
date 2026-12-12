//! The one policy value this app writes, `ConsentPromptBehaviorAdmin`, and the rules that
//! decide when it may write it. The rules are pure; `Store` is the seam between them and the
//! registry, so tests run them against memory and never touch the real policy.

pub const POLICY_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
pub const STATE_KEY: &str = r"SOFTWARE\UacMaintenanceTray";
/// Windows' default: prompt for consent for non-Windows binaries.
pub const DEFAULT_CONSENT: u32 = 5;
pub const SILENT: u32 = 0;

/// What the app remembers, under `HKLM\SOFTWARE\UacMaintenanceTray`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The owner wants silent elevation.
    pub want_silent: bool,
    /// The app wrote `0` and has not seen another value since.
    pub owned: bool,
    /// The value the app replaced, written back when silent elevation is turned off.
    pub original: Option<u32>,
}

/// What Windows has now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observed {
    pub enable_lua: Option<u32>,
    pub consent: Option<u32>,
}

impl Observed {
    pub fn uac_on(self) -> bool {
        self.enable_lua.is_none_or(|v| v != 0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Silent,
    Prompting,
    /// A value written elsewhere replaced ours; shown until the owner toggles again.
    ChangedElsewhere,
    UacOff,
}

/// What one reconcile step decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub state: State,
    /// The consent value to write, if any. Always written before `state` is saved.
    pub write: Option<u32>,
    /// A value written elsewhere replaced ours: tell the owner.
    pub changed_elsewhere: bool,
}

/// Brings Windows in line with what the owner wants, without ever overwriting a value
/// that someone else wrote after this app.
pub fn reconcile(state: State, seen: Observed) -> Plan {
    let keep = Plan { state, write: None, changed_elsewhere: false };
    if !seen.uac_on() {
        // EnableLUA is off: this app never touches it, and the consent value means nothing.
        return keep;
    }
    let silent_now = seen.consent == Some(SILENT);
    if state.owned && !silent_now {
        return Plan { state: State { want_silent: false, owned: false, original: None }, write: None, changed_elsewhere: true };
    }
    match (state.want_silent, state.owned) {
        (true, false) if silent_now => {
            // Already silent, set by someone else: adopt it, and prompt by default when turned off.
            Plan { state: State { owned: true, original: None, ..state }, ..keep }
        }
        (true, false) => Plan { state: State { want_silent: true, owned: true, original: seen.consent }, write: Some(SILENT), changed_elsewhere: false },
        (false, true) => Plan {
            state: State { want_silent: false, owned: false, original: None },
            write: Some(state.original.filter(|&v| v != SILENT).unwrap_or(DEFAULT_CONSENT)),
            changed_elsewhere: false,
        },
        _ => keep,
    }
}

pub fn status(seen: Observed, changed_elsewhere: bool) -> Status {
    if !seen.uac_on() {
        Status::UacOff
    } else if seen.consent == Some(SILENT) {
        Status::Silent
    } else if changed_elsewhere {
        Status::ChangedElsewhere
    } else {
        Status::Prompting
    }
}

pub trait Store {
    fn observe(&self) -> Observed;
    fn load(&self) -> State;
    fn save(&mut self, state: &State) -> windows_core::Result<()>;
    fn write_consent(&mut self, value: u32) -> windows_core::Result<()>;
}

/// Runs one reconcile step against a store. Returns whether a value written elsewhere
/// replaced ours.
pub fn apply(store: &mut impl Store) -> windows_core::Result<bool> {
    let plan = reconcile(store.load(), store.observe());
    if let Some(v) = plan.write {
        store.write_consent(v)?;
    }
    store.save(&plan.state)?;
    if let Some(v) = plan.write {
        crate::log::event(&format!("ConsentPromptBehaviorAdmin set to {v}"));
    }
    if plan.changed_elsewhere {
        crate::log::event("ConsentPromptBehaviorAdmin changed outside the app; silent elevation turned off");
    }
    Ok(plan.changed_elsewhere)
}

/// The owner's switch: records the wish, then reconciles.
pub fn set_silent(store: &mut impl Store, on: bool) -> windows_core::Result<bool> {
    let state = store.load();
    store.save(&State { want_silent: on, ..state })?;
    apply(store)
}

/// The registry, as the elevated tray sees it.
pub struct Registry;

impl Store for Registry {
    fn observe(&self) -> Observed {
        Observed { enable_lua: crate::reg::get_dword(POLICY_KEY, "EnableLUA"), consent: crate::reg::get_dword(POLICY_KEY, "ConsentPromptBehaviorAdmin") }
    }

    fn load(&self) -> State {
        State {
            want_silent: crate::reg::get_dword(STATE_KEY, "WantSilent") == Some(1),
            owned: crate::reg::get_dword(STATE_KEY, "Owned") == Some(1),
            original: crate::reg::get_dword(STATE_KEY, "Original"),
        }
    }

    fn save(&mut self, state: &State) -> windows_core::Result<()> {
        crate::reg::set_dword(STATE_KEY, "WantSilent", state.want_silent as u32)?;
        crate::reg::set_dword(STATE_KEY, "Owned", state.owned as u32)?;
        match state.original {
            Some(v) => crate::reg::set_dword(STATE_KEY, "Original", v),
            None => crate::reg::delete_value(STATE_KEY, "Original"),
        }
    }

    fn write_consent(&mut self, value: u32) -> windows_core::Result<()> {
        crate::reg::set_dword(POLICY_KEY, "ConsentPromptBehaviorAdmin", value)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Windows and the app's state, in memory.
    pub struct Memory {
        pub seen: Observed,
        pub state: State,
        pub writes: Vec<u32>,
    }

    impl Memory {
        pub fn new(consent: u32) -> Self {
            Self { seen: Observed { enable_lua: Some(1), consent: Some(consent) }, state: State::default(), writes: Vec::new() }
        }
    }

    impl Store for Memory {
        fn observe(&self) -> Observed {
            self.seen
        }
        fn load(&self) -> State {
            self.state
        }
        fn save(&mut self, state: &State) -> windows_core::Result<()> {
            self.state = *state;
            Ok(())
        }
        fn write_consent(&mut self, value: u32) -> windows_core::Result<()> {
            self.seen.consent = Some(value);
            self.writes.push(value);
            Ok(())
        }
    }

    #[test]
    fn turning_on_saves_the_replaced_value_and_turning_off_restores_it() {
        let mut m = Memory::new(2);
        assert!(!set_silent(&mut m, true).unwrap());
        assert_eq!(m.seen.consent, Some(0));
        assert_eq!(m.state, State { want_silent: true, owned: true, original: Some(2) });
        assert!(!set_silent(&mut m, false).unwrap());
        assert_eq!(m.seen.consent, Some(2));
        assert_eq!(m.state, State::default());
        assert_eq!(m.writes, [0, 2]);
    }

    #[test]
    fn a_later_value_written_elsewhere_wins() {
        let mut m = Memory::new(5);
        set_silent(&mut m, true).unwrap();
        // Group Policy, an administrator or another tool sets prompting again.
        m.seen.consent = Some(1);
        assert!(apply(&mut m).unwrap());
        assert_eq!(m.seen.consent, Some(1));
        assert_eq!(m.state, State::default());
        assert_eq!(m.writes, [0]);
        // Next sign-in: nothing is written again.
        assert!(!apply(&mut m).unwrap());
        assert_eq!(m.writes, [0]);
        assert_eq!(status(m.seen, true), Status::ChangedElsewhere);
    }

    #[test]
    fn the_owner_can_override_a_change_made_elsewhere() {
        let mut m = Memory::new(5);
        set_silent(&mut m, true).unwrap();
        m.seen.consent = Some(1);
        apply(&mut m).unwrap();
        set_silent(&mut m, true).unwrap();
        assert_eq!(m.seen.consent, Some(0));
        assert_eq!(m.state.original, Some(1));
    }

    #[test]
    fn our_own_write_seen_by_the_watcher_changes_nothing() {
        let mut m = Memory::new(5);
        set_silent(&mut m, true).unwrap();
        let before = m.state;
        assert!(!apply(&mut m).unwrap());
        assert_eq!(m.state, before);
        assert_eq!(m.writes, [0]);
    }

    #[test]
    fn enable_lua_off_means_hands_off() {
        let mut m = Memory::new(5);
        m.seen.enable_lua = Some(0);
        set_silent(&mut m, true).unwrap();
        assert!(m.writes.is_empty());
        assert_eq!(status(m.seen, false), Status::UacOff);
    }

    #[test]
    fn already_silent_is_adopted_and_turning_off_prompts_by_default() {
        let mut m = Memory::new(0);
        set_silent(&mut m, true).unwrap();
        assert!(m.writes.is_empty());
        assert!(m.state.owned);
        set_silent(&mut m, false).unwrap();
        assert_eq!(m.seen.consent, Some(DEFAULT_CONSENT));
    }

    #[test]
    fn a_missing_consent_value_restores_the_windows_default() {
        let mut m = Memory::new(5);
        m.seen.consent = None;
        set_silent(&mut m, true).unwrap();
        assert_eq!(m.state.original, None);
        set_silent(&mut m, false).unwrap();
        assert_eq!(m.seen.consent, Some(DEFAULT_CONSENT));
    }

    #[test]
    fn status_reads_what_windows_has() {
        let on = Observed { enable_lua: Some(1), consent: Some(0) };
        let off = Observed { enable_lua: Some(1), consent: Some(5) };
        assert_eq!(status(on, false), Status::Silent);
        assert_eq!(status(off, false), Status::Prompting);
        assert_eq!(status(off, true), Status::ChangedElsewhere);
    }
}
