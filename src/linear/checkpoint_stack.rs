// SPDX-FileCopyrightText: 2027 undoredo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;

use crate::{ApplyCheckpoint, ExtractCheckpoint};

/// A checkpoint-based undo stack.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct CheckpointStack<C> {
    done: Vec<C>,
}

impl<C> CheckpointStack<C> {
    /// Returns a slice of the underlying stack of done checkpoints.
    #[inline(always)]
    pub fn done(&self) -> &[C] {
        &self.done
    }

    /// Create a new empty checkpoint stack.
    #[inline(always)]
    pub fn new() -> Self {
        Self { done: Vec::new() }
    }

    /// Restore the last committed state.
    #[inline]
    pub fn undo<T>(&mut self, target: &mut T) -> bool
    where
        C: ApplyCheckpoint<T>,
    {
        let Some(previous) = self.done.pop() else {
            return false;
        };

        previous.apply_checkpoint(target);

        true
    }
}

impl<C> CheckpointStack<C> {
    /// Extract a checkpoint of the target and push it onto the *done* stack.
    #[inline(always)]
    pub fn commit<T>(&mut self, target: &mut T)
    where
        C: ExtractCheckpoint<T>,
    {
        self.done.push(C::extract_checkpoint(target));
    }
}

// TODO?: tests.
