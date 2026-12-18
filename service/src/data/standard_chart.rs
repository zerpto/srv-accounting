//! The chart of accounts a new tenant starts with.
//!
//! Ported from the monolith (`migration::chart_of_accounts::CHART`): a standard
//! Indonesian chart, with English names. Tenants rename, move and add accounts
//! freely once it is seeded (see `accounts::Model::seed_default_chart`).
//!
//! Codes are `<class>-<group><account>`: class 1 assets, 2 liabilities,
//! 3 equity, 4 revenue, 5 cost of sales, 6 operating and other expenses.
//! Headers (`postable: false`) only group the accounts below them, which name
//! their header in `parent`. A header always precedes its children, and a
//! child has the type of its header.

use super::chart_entry::ChartEntry;
use crate::models::accounts::AccountType;

const ASSET: AccountType = AccountType::Asset;
const LIABILITY: AccountType = AccountType::Liability;
const EQUITY: AccountType = AccountType::Equity;
const REVENUE: AccountType = AccountType::Revenue;
const EXPENSE: AccountType = AccountType::Expense;

/// Code of Accounts Receivable, the control account of customer invoices.
pub const ACCOUNTS_RECEIVABLE_CODE: &str = "1-1300";
/// Code of Vendor Advances, which holds down payments to vendors.
pub const VENDOR_ADVANCES_CODE: &str = "1-1800";
/// Code of Accounts Payable, the control account of vendor bills.
pub const ACCOUNTS_PAYABLE_CODE: &str = "2-1100";
/// Code of Unearned Revenue, which holds customer money no invoice has taken.
pub const UNEARNED_REVENUE_CODE: &str = "2-1600";

pub const CHART: &[ChartEntry] = &[
    // Assets
    ChartEntry::header(
        "1-1000",
        "Current Assets",
        "Cash and other assets you expect to use or turn into cash within a year.",
        ASSET),
    ChartEntry::account(
        "1-1100",
        "Cash on Hand",
        "Physical cash kept at the office or in the till.",
        ASSET, "1-1000"),
    ChartEntry::account(
        "1-1200",
        "Bank",
        "Money held in your business bank accounts.",
        ASSET, "1-1000"),
    ChartEntry::account(
        ACCOUNTS_RECEIVABLE_CODE,
        "Accounts Receivable",
        "Money customers owe you for invoices not yet paid.",
        ASSET, "1-1000"),
    ChartEntry::account(
        "1-1400",
        "Other Receivables",
        "Money owed to you by anyone other than customers, such as staff loans or deposits.",
        ASSET, "1-1000"),
    ChartEntry::account(
        "1-1500",
        "Inventory",
        "The cost of goods you hold for sale, until they are sold.",
        ASSET, "1-1000"),
    ChartEntry::account(
        "1-1600",
        "Prepaid Expenses",
        "Costs paid in advance, such as insurance or rent, that will be used up over time.",
        ASSET, "1-1000"),
    ChartEntry::account(
        "1-1700",
        "VAT Input (PPN Masukan)",
        "Input VAT (PPN Masukan) you paid on purchases, which you can credit against the VAT you collect.",
        ASSET, "1-1000"),
    ChartEntry::account(
        VENDOR_ADVANCES_CODE,
        "Vendor Advances",
        "Money paid to vendors before you received their goods or services.",
        ASSET, "1-1000"),
    ChartEntry::header(
        "1-2000",
        "Fixed Assets",
        "Long-lasting assets you use in the business rather than sell.",
        ASSET),
    ChartEntry::account(
        "1-2100",
        "Land",
        "The cost of land the business owns.",
        ASSET, "1-2000"),
    ChartEntry::account(
        "1-2200",
        "Buildings",
        "The cost of buildings the business owns.",
        ASSET, "1-2000"),
    ChartEntry::account(
        "1-2300",
        "Vehicles",
        "The cost of cars, motorbikes and trucks the business owns.",
        ASSET, "1-2000"),
    ChartEntry::account(
        "1-2400",
        "Equipment and Furniture",
        "The cost of machines, tools, computers and furniture the business owns.",
        ASSET, "1-2000"),
    ChartEntry::account(
        "1-2900",
        "Accumulated Depreciation",
        "The total depreciation written off your fixed assets so far; it reduces their book value.",
        ASSET, "1-2000"),
    // Liabilities
    ChartEntry::header(
        "2-1000",
        "Current Liabilities",
        "Debts and obligations you expect to settle within a year.",
        LIABILITY),
    ChartEntry::account(
        ACCOUNTS_PAYABLE_CODE,
        "Accounts Payable",
        "Money you owe vendors for bills not yet paid.",
        LIABILITY, "2-1000"),
    ChartEntry::account(
        "2-1200",
        "Accrued Expenses",
        "Costs you have incurred but not yet been billed or paid for, such as utilities used this month.",
        LIABILITY, "2-1000"),
    ChartEntry::account(
        "2-1300",
        "VAT Output (PPN Keluaran)",
        "Output VAT (PPN Keluaran) you collected from customers and owe to the tax office.",
        LIABILITY, "2-1000"),
    ChartEntry::account(
        "2-1400",
        "Income Tax Payable (PPh)",
        "Income tax (PPh) withheld from payments that you still owe to the tax office.",
        LIABILITY, "2-1000"),
    ChartEntry::account(
        "2-1500",
        "Salaries Payable",
        "Salaries and wages earned by staff but not yet paid.",
        LIABILITY, "2-1000"),
    ChartEntry::account(
        UNEARNED_REVENUE_CODE,
        "Unearned Revenue",
        "Payments received from customers for goods or services you have not yet delivered.",
        LIABILITY, "2-1000"),
    ChartEntry::header(
        "2-2000",
        "Long-term Liabilities",
        "Debts that fall due in more than a year.",
        LIABILITY),
    ChartEntry::account(
        "2-2100",
        "Bank Loans",
        "The principal you still owe on bank loans.",
        LIABILITY, "2-2000"),
    // Equity
    ChartEntry::header(
        "3-1000",
        "Equity",
        "The owners' share of the business.",
        EQUITY),
    ChartEntry::account(
        "3-1100",
        "Paid-in Capital",
        "Money and assets the owners have put into the business.",
        EQUITY, "3-1000"),
    ChartEntry::account(
        "3-1200",
        "Retained Earnings",
        "Profits earned in past years and kept in the business.",
        EQUITY, "3-1000"),
    ChartEntry::account(
        "3-1300",
        "Owner Drawings",
        "Money the owners have taken out of the business for personal use.",
        EQUITY, "3-1000"),
    // Revenue
    ChartEntry::header(
        "4-1000",
        "Operating Revenue",
        "Income from the business's main activity.",
        REVENUE),
    ChartEntry::account(
        "4-1100",
        "Sales Revenue",
        "Income from selling goods.",
        REVENUE, "4-1000"),
    ChartEntry::account(
        "4-1200",
        "Service Revenue",
        "Income from services you provide.",
        REVENUE, "4-1000"),
    ChartEntry::header(
        "4-2000",
        "Other Income",
        "Income from sources other than the main activity.",
        REVENUE),
    ChartEntry::account(
        "4-2100",
        "Interest Income",
        "Interest earned on bank balances and loans you have given.",
        REVENUE, "4-2000"),
    ChartEntry::account(
        "4-2200",
        "Foreign Exchange Gain",
        "Gains from changes in exchange rates on foreign currency.",
        REVENUE, "4-2000"),
    ChartEntry::account(
        "4-2900",
        "Other Income",
        "Any other income that does not fit the accounts above.",
        REVENUE, "4-2000"),
    // Cost of sales
    ChartEntry::header(
        "5-1000",
        "Cost of Sales",
        "The direct cost of what you sell.",
        EXPENSE),
    ChartEntry::account(
        "5-1100",
        "Cost of Goods Sold",
        "The cost of the goods you sold, taken from inventory when they are sold.",
        EXPENSE, "5-1000"),
    ChartEntry::account(
        "5-1200",
        "Direct Labor",
        "Wages of staff who directly produce what you sell.",
        EXPENSE, "5-1000"),
    // Expenses
    ChartEntry::header(
        "6-1000",
        "Operating Expenses",
        "The everyday costs of running the business.",
        EXPENSE),
    ChartEntry::account(
        "6-1100",
        "Salaries and Wages",
        "Pay for your staff, including allowances and overtime.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1200",
        "Rent",
        "Rent for offices, shops and warehouses.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1300",
        "Utilities",
        "Electricity, water, internet and phone bills.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1400",
        "Office Supplies",
        "Stationery, printing and small items used in the office.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1500",
        "Marketing and Advertising",
        "Advertising, promotions and other costs of finding customers.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1600",
        "Transportation and Travel",
        "Fuel, parking, tickets and lodging for business trips.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1700",
        "Depreciation Expense",
        "The share of fixed assets' cost written off as an expense this period.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1800",
        "Professional Fees",
        "Fees paid to accountants, lawyers, consultants and other professionals.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-1900",
        "Taxes and Licenses",
        "Business taxes, permits and licence fees, other than income tax.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-2000",
        "Bank Charges",
        "Fees the bank charges for accounts, transfers and payments.",
        EXPENSE, "6-1000"),
    ChartEntry::account(
        "6-2900",
        "Other Operating Expenses",
        "Any other running cost that does not fit the accounts above.",
        EXPENSE, "6-1000"),
    ChartEntry::header(
        "6-8000",
        "Non-operating Expenses",
        "Costs that are not part of the main business activity.",
        EXPENSE),
    ChartEntry::account(
        "6-8100",
        "Interest Expense",
        "Interest you pay on loans.",
        EXPENSE, "6-8000"),
    ChartEntry::account(
        "6-8200",
        "Foreign Exchange Loss",
        "Losses from changes in exchange rates on foreign currency.",
        EXPENSE, "6-8000"),
];
