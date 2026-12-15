//! Pure domain types: no I/O, no logging of personal data.

mod request;
mod tenant;

pub use request::{RequestState, TransitionError};
pub use tenant::{DomainError, Redacted, Role, Subject, SubjectId, Tenant, TenantId};
