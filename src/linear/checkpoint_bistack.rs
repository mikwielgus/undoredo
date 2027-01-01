// SPDX-FileCopyrightText: 2027 undoredo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;

/// A checkpoint-based history bistack for linear undo-redo action.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct CheckpointBistack<C> {
    done: Vec<C>,
    undone: Vec<C>,
}

impl<C> CheckpointBistack<C> {
    /// Returns a slice of the underlying stack of done edits.
    #[inline(always)]
    pub fn done(&self) -> &[C] {
        &self.done
    }

    /// Returns a slice of the underlying stack of undone edits.
    #[inline(always)]
    pub fn undone(&self) -> &[C] {
        &self.undone
    }

    /// Create a new empty checkpoint bistack.
    #[inline(always)]
    pub fn new() -> Self {
        Self {
            done: Vec::new(),
            undone: Vec::new(),
        }
    }

    /// Restore the last committed state.
    #[inline]
    pub fn undo(&mut self, target: &mut C) -> bool {
        let Some(previous) = self.done.pop() else {
            return false;
        };

        *target = previous;
        return true;
    }

    /// Restore the last undone committed state.
    #[inline]
    pub fn redo(&mut self, target: &mut C) -> bool {
        let Some(next) = self.undone.pop() else {
            return false;
        };

        *target = next;
        return true;
    }
}

impl<C: Clone> CheckpointBistack<C> {
    /// Push a checkout of the target onto the *done* stack.
    ///
    /// This clears the *undone* stack.
    #[inline]
    pub fn commit(&mut self, target: &mut C) {
        self.done.push(target.clone());
    }
}

// TODO?: tests.
