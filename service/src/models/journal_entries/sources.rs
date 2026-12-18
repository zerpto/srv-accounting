/// An entry typed by hand, the only kind this service's API creates itself.
pub const MANUAL: &str = "manual";

/// Where an entry came from: typed by hand, or created by a document. The
/// values of `source` in the API contract.
pub const SOURCES: [&str; 20] = [
    MANUAL,
    "ar_invoice",
    "ar_payment",
    "ap_invoice",
    "ap_payment",
    "ap_payment_allocation",
    "goods_receipt",
    "delivery",
    "stock_adjustment",
    "bank_adjustment",
    "cash_transfer",
    "expense",
    "income",
    "credit_card_payment",
    "purchase_return",
    "ap_credit_note",
    "ap_credit_note_refund",
    "asset_depreciation",
    "asset_disposal",
    "tax_withholding",
];
