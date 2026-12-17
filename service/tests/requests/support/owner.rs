use loco_rs::app::AppContext;
use uuid::Uuid;

use super::{token_for, AuthorizationStub};

/// A signed-in user of a fresh tenant (base currency IDR) holding every
/// accounting permission, while the IAM stand-in is alive.
pub struct Owner {
    pub token: String,
    // pub tenant: Uuid,
    _authorization: AuthorizationStub,
}

impl Owner {
    pub fn sign_in(ctx: &AppContext) -> Self {
        let (user, tenant) = (Uuid::now_v7(), Uuid::now_v7());
        let authorization = AuthorizationStub::with_tenants(
            &[(
                user,
                &[
                    "zerpto.accounting.accounts.read",
                    "zerpto.accounting.accounts.manage",
                    "zerpto.accounting.cash.read",
                    "zerpto.accounting.cash.manage",
                    "zerpto.accounting.journal.read",
                    "zerpto.accounting.journal.manage",
                    "zerpto.accounting.periods.read",
                    "zerpto.accounting.periods.manage",
                ],
            )],
            &[(tenant, "IDR")],
        );
        Self {
            token: token_for(ctx, user, tenant),
            // tenant,
            _authorization: authorization,
        }
    }
}
