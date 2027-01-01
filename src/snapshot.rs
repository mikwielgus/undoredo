// SPDX-FileCopyrightText: 2026 undoredo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{ApplyCheckpoint, ApplyEdit, ExtractCheckpoint, ExtractEdit, RevertEdit};

/// A snapshot of the whole state of a container.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct Snapshot<T> {
    state: T,
}

impl<T> Snapshot<T> {
    /// Create a new snapshot from a state of a target.
    #[inline(always)]
    pub fn new(state: T) -> Self {
        Self { state }
    }

    /// Dissolve the snapshot, returning the state it was holding.
    #[inline(always)]
    pub fn dissolve(self) -> T {
        self.state
    }
}

impl<T: Clone> ApplyEdit<T> for Snapshot<T> {
    #[inline(always)]
    fn apply_edit(self, target: &mut T) {
        *target = self.state;
    }
}

impl<T: Clone> RevertEdit<T> for Snapshot<T> {
    #[inline]
    fn revert_edit(self, target: &mut T) -> Self {
        let reverse = Self::new(target.clone());
        *target = self.state;

        reverse
    }
}

impl<T: Clone> ExtractEdit<T> for Snapshot<T> {
    #[inline(always)]
    fn extract_edit(target: &mut T) -> Self {
        Self::new(target.clone())
    }
}

impl<T: Clone> ApplyCheckpoint<T> for Snapshot<T> {
    #[inline(always)]
    fn apply_checkpoint(self, target: &mut T) {
        *target = self.state;
    }
}

impl<T: Clone> ExtractCheckpoint<T> for Snapshot<T> {
    #[inline(always)]
    fn extract_checkpoint(target: &mut T) -> Self {
        Self::new(target.clone())
    }
}
