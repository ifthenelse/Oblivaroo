use std::fmt;

/// Lifecycle of a removal request. `Sent`, `Received`, `DeclaredDeleted` and
/// `Verified` are deliberately distinct: a request is not a deletion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestState {
    Drafted,
    Approved,
    Sent,
    Received,
    Answered,
    DeclaredDeleted,
    Verified,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionError {
    pub from: RequestState,
    pub to: RequestState,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "illegal transition {:?} -> {:?}", self.from, self.to)
    }
}

impl std::error::Error for TransitionError {}

impl RequestState {
    pub fn transition(self, to: RequestState) -> Result<RequestState, TransitionError> {
        use RequestState::*;
        let ok = matches!(
            (self, to),
            (Drafted, Approved | Rejected)
                | (Approved, Sent | Rejected)
                | (Sent, Received | Expired)
                | (Received, Answered)
                | (Answered, DeclaredDeleted | Rejected)
                | (DeclaredDeleted, Verified)
        );
        if ok {
            Ok(to)
        } else {
            Err(TransitionError { from: self, to })
        }
    }
}
