// SPDX-FileCopyrightText: 2027 undoredo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;

use crate::{ApplyCheckpoint, ExtractCheckpoint};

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
    pub fn undo<T>(&mut self, target: &mut T) -> bool
    where
        C: ApplyCheckpoint<T> + ExtractCheckpoint<T>,
    {
        let Some(previous) = self.done.pop() else {
            return false;
        };

        self.undone.push(C::extract_checkpoint(target));
        previous.apply_checkpoint(target);

        true
    }

    /// Restore the last undone committed state.
    #[inline]
    pub fn redo<T>(&mut self, target: &mut T) -> bool
    where
        C: ApplyCheckpoint<T> + ExtractCheckpoint<T>,
    {
        let Some(next) = self.undone.pop() else {
            return false;
        };

        self.done.push(C::extract_checkpoint(target));
        next.apply_checkpoint(target);

        true
    }
}

impl<C> CheckpointBistack<C> {
    /// Push a checkout of the target onto the *done* stack.
    ///
    /// This clears the *undone* stack.
    #[inline(always)]
    pub fn commit<T>(&mut self, target: &mut T)
    where
        C: ExtractCheckpoint<T>,
    {
        self.done.push(C::extract_checkpoint(target));
        self.undone.clear();
    }
}

// TODO?: tests.
