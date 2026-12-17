//! Cash accounts: the bank accounts, e-wallets and cash boxes money is paid
//! from and into. Each keeps its balance in one ledger account.

mod balance;
mod changes;
mod detail;
mod error;
mod kind;
mod ledger_totals;
mod model;
mod new_cash_account;
mod status;

pub use changes::CashAccountChanges;
pub use detail::Detail;
pub use error::CashAccountError;
pub use kind::CashAccountKind;
pub use new_cash_account::NewCashAccount;
pub use status::CashAccountStatus;

pub use super::_entities::cash_accounts::{ActiveModel, Column, Entity, Model};
