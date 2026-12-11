//! Candidate sequential authority bookkeeping, independent of wire encoding.
//! Callers must authenticate evidence before admission. Not a production gate.

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Admission {
    Accepted,
    Fork,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WindowError {
    InvalidRevision,
    MissingPredecessor,
    RevisionLimit,
}

pub(crate) struct AuthorityWindow {
    known: Vec<([u8; 32], u64)>,
    limit: usize,
    forked: bool,
}

impl AuthorityWindow {
    pub(crate) fn new(digest: [u8; 32], sequence: u64, limit: usize) -> Self {
        Self {
            known: vec![(digest, sequence)],
            limit,
            forked: false,
        }
    }

    pub(crate) fn admit(
        &mut self,
        digest: [u8; 32],
        predecessor: [u8; 32],
        sequence: u64,
    ) -> Result<Admission, WindowError> {
        if self.known.iter().any(|(id, _)| *id == digest) {
            return Err(WindowError::InvalidRevision);
        }
        if self.forked {
            return Ok(Admission::Fork);
        }
        let parent = self.known.iter().find(|(id, _)| *id == predecessor);
        let Some((_, parent_sequence)) = parent else {
            return Err(WindowError::MissingPredecessor);
        };
        if parent_sequence.checked_add(1) != Some(sequence) {
            return Err(WindowError::InvalidRevision);
        }
        if self.known.len() > self.limit {
            return Err(WindowError::RevisionLimit);
        }
        self.forked = self.known.iter().any(|(_, seq)| *seq == sequence);
        self.known.push((digest, sequence));
        Ok(if self.forked {
            Admission::Fork
        } else {
            Admission::Accepted
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test;

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    #[cfg_attr(not(target_arch = "wasm32"), test)]
    fn competing_successors_quarantine_in_either_order() {
        for (first, second) in [(2, 3), (3, 2)] {
            let mut window = AuthorityWindow::new([1; 32], 10, 4);
            assert_eq!(
                window.admit([first; 32], [1; 32], 11),
                Ok(Admission::Accepted)
            );
            assert_eq!(window.admit([second; 32], [1; 32], 11), Ok(Admission::Fork));
            assert_eq!(window.admit([4; 32], [first; 32], 12), Ok(Admission::Fork));
        }
    }

    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    #[cfg_attr(not(target_arch = "wasm32"), test)]
    fn rejects_missing_parent_wrong_sequence_and_limit() {
        let mut window = AuthorityWindow::new([1; 32], 10, 1);
        assert_eq!(
            window.admit([3; 32], [2; 32], 12),
            Err(WindowError::MissingPredecessor)
        );
        assert_eq!(
            window.admit([2; 32], [1; 32], 12),
            Err(WindowError::InvalidRevision)
        );
        assert_eq!(window.admit([2; 32], [1; 32], 11), Ok(Admission::Accepted));
        assert_eq!(
            window.admit([3; 32], [2; 32], 12),
            Err(WindowError::RevisionLimit)
        );
    }
}
