//! Controlled/uncontrolled state bridge and shared overlay open context.

use nsh_core::prelude::*;

/// Bridges an optional controlled [`Prop`] with an internal uncontrolled [`Signal`].
pub struct Controllable<T: Clone + PartialEq + 'static> {
    controlled: Prop<Option<T>>,
    internal: Signal<T>,
}

impl<T: Clone + PartialEq + 'static> Clone for Controllable<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for Controllable<T> {}

impl<T: Clone + PartialEq + 'static> Controllable<T> {
    /// Creates a controllable state seeded from `default_value`.
    pub fn new(controlled: Prop<Option<T>>, default_value: T) -> Self {
        let initial = controlled.get_untracked().unwrap_or(default_value);
        Self {
            controlled,
            internal: signal(initial),
        }
    }

    /// Reads the current value reactively (tracked).
    pub fn get(self) -> T {
        self.controlled.get().unwrap_or_else(|| self.internal.get())
    }

    /// Reads the current value without subscribing.
    pub fn get_untracked(self) -> T {
        self.controlled
            .get_untracked()
            .unwrap_or_else(|| self.internal.get_untracked())
    }

    /// Updates internal state when uncontrolled and returns the requested next value.
    pub fn set(self, next: T) -> T {
        if self.controlled.get_untracked().is_none() {
            self.internal.set(next.clone());
        }
        next
    }
}

/// Shared open/close context for compound overlay components (`GlassDialog`, `GlassPopover`).
#[derive(Clone, Copy)]
pub struct OpenContext {
    /// Whether the overlay is currently open.
    pub open: Controllable<bool>,
    on_close_trigger: Signal<u64>,
}

impl OpenContext {
    /// Creates a new overlay context.
    pub fn new(open: Prop<Option<bool>>, default_open: bool) -> Self {
        Self {
            open: Controllable::new(open, default_open),
            on_close_trigger: signal(0),
        }
    }

    /// Returns whether the overlay is currently open (tracked).
    pub fn is_open(self) -> bool {
        self.open.get()
    }

    /// Requests the overlay to close.
    pub fn close(self) {
        let _ = self.open.set(false);
        self.on_close_trigger.update(|n| *n = n.wrapping_add(1));
    }

    /// Requests the overlay to open.
    pub fn open_now(self) {
        let _ = self.open.set(true);
    }

    /// Toggles the overlay open state and returns the new target value.
    pub fn toggle(self) -> bool {
        let next = !self.open.get_untracked();
        self.open.set(next)
    }

    /// Reactive counter incremented whenever a child requests close.
    pub fn close_signal(self) -> Signal<u64> {
        self.on_close_trigger
    }
}
