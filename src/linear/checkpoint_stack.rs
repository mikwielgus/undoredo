// SPDX-FileCopyrightText: 2027 undoredo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;

/// A checkpoint-based undo stack.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct CheckpointStack<C> {
    done: Vec<C>,
}

impl<C> CheckpointStack<C> {
    /// Returns a slice of the underlying stack of done edits.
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
    pub fn undo(&mut self, target: &mut C) -> bool {
        let Some(previous) = self.done.pop() else {
            return false;
        };

        *target = previous;
        return true;
    }
}

impl<C: Clone> CheckpointStack<C> {
    /// Push a checkout of the target onto the *done* stack.
    #[inline]
    pub fn commit(&mut self, target: &mut C) {
        self.done.push(target.clone());
    }
}

// TODO?: tests.
