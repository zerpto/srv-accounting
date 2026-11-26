//! Stand-ins for the outside world, on the port `config/test.yaml` points at:
//! IAM's `Authorization` and `Tenants` (18806), signed tokens for a caller,
//! and how a test calls the API.

mod authorization;
mod call;
mod owner;
mod tenants;
mod token;

pub use authorization::AuthorizationStub;
pub use call::call;
pub use owner::Owner;
pub use token::{token_for, token_without_tenant};
