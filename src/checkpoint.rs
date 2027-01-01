// SPDX-FileCopyrightText: 2027 undoredo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

/// Apply a checkpoint to a target.
pub trait ApplyCheckpoint<T> {
    /// Apply a checkpoint to a target.
    fn apply_checkpoint(self, target: &mut T);
}

/// Extract a checkpoint corresponding to the current state of a target.
pub trait ExtractCheckpoint<T> {
    /// Extract a checkpoint corresponding to the current state of a target.
    fn extract_checkpoint(target: &mut T) -> Self;
}
