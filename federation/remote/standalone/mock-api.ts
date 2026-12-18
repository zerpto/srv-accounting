import type { ExtensionApiFetch } from "@zerpto/ui/extension";

/**
 * Stands in for the platform API: accounts, journal entries, periods and cash accounts kept in
 * memory (lost on reload). Everything else is answered `404`. Add canned answers here with each new call.
 */

type Account = {
  id: string;
  code: string;
  name: string;
  description: string | null;
  type: "asset" | "liability" | "equity" | "revenue" | "expense";
  parent_id: string | null;
  is_postable: boolean;
  normal_balance: "debit" | "credit";
  status: "active" | "archived";
  created_at: string;
};

let nextId = 100;
const uuid = (prefix: string) =>
  `${prefix}-00000000-0000-7000-8000-${String(nextId++).padStart(12, "0")}`;

const account = (
  number: number,
  code: string,
  name: string,
  type: Account["type"],
  parent: number | null,
  is_postable = true,
): Account => ({
  id: `acc-00000000-0000-7000-8000-${String(number).padStart(12, "0")}`,
  code,
  name,
  description: null,
  type,
  parent_id:
    parent === null ? null : `acc-00000000-0000-7000-8000-${String(parent).padStart(12, "0")}`,
  is_postable,
  normal_balance: type === "asset" || type === "expense" ? "debit" : "credit",
  status: "active",
  created_at: "2026-09-01T02:00:00Z",
});

const accounts: Account[] = [
  account(1, "1-0000", "Aset", "asset", null, false),
  account(2, "1-1000", "Kas dan Bank", "asset", 1, false),
  account(3, "1-1100", "Kas", "asset", 2),
  account(4, "1-1200", "Bank BCA", "asset", 2),
  account(5, "2-0000", "Liabilitas", "liability", null, false),
  account(6, "2-1000", "Utang Usaha", "liability", 5),
  account(7, "3-1000", "Modal Disetor", "equity", null),
  account(8, "4-1000", "Penjualan", "revenue", null),
  account(9, "5-0000", "Beban Operasional", "expense", null, false),
  account(10, "5-1000", "Beban Listrik", "expense", 9),
  account(11, "5-9000", "Beban Lain-lain", "expense", 9),
];
accounts[10].status = "archived";

type Line = { account_id: string; description: string | null; debit: string; credit: string };
type Entry = {
  id: string;
  number: string;
  date: string;
  description: string;
  currency: string;
  lines: Line[];
  period_id: string;
  source: string;
  source_id: string | null;
  status: "posted" | "reversed";
  created_at: string;
};

type Period = {
  id: string;
  name: string;
  start_date: string;
  end_date: string;
  status: "open" | "closed";
  closed_at: string | null;
};

const period = (month: number, status: Period["status"]): Period => ({
  id: `per-00000000-0000-7000-8000-${String(month).padStart(12, "0")}`,
  name: `2026-${String(month).padStart(2, "0")}`,
  start_date: `2026-${String(month).padStart(2, "0")}-01`,
  end_date: `2026-${String(month).padStart(2, "0")}-${[31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1]}`,
  status,
  closed_at: status === "closed" ? `2026-${String(month + 1).padStart(2, "0")}-02T03:50:00Z` : null,
});

const periods: Period[] = [
  period(8, "closed"),
  period(9, "closed"),
  period(10, "open"),
  period(11, "open"),
  period(12, "open"),
];

const entries: Entry[] = [
  {
    id: "jen-00000000-0000-7000-8000-000000000001",
    number: "JE-2026-0001",
    date: "2026-10-05",
    description: "Setoran modal awal",
    currency: "IDR",
    lines: [
      { account_id: accounts[3].id, description: null, debit: "50000000.00", credit: "0.00" },
      {
        account_id: accounts[6].id,
        description: "Modal pemilik",
        debit: "0.00",
        credit: "50000000.00",
      },
    ],
    period_id: periods[2].id,
    source: "manual",
    source_id: null,
    status: "posted",
    created_at: "2026-10-05T03:00:00Z",
  },
  {
    id: "jen-00000000-0000-7000-8000-000000000002",
    number: "JE-2026-0002",
    date: "2026-10-12",
    description: "Faktur penjualan INV-0001",
    currency: "IDR",
    lines: [
      { account_id: accounts[3].id, description: null, debit: "1500000.50", credit: "0.00" },
      { account_id: accounts[7].id, description: null, debit: "0.00", credit: "1500000.50" },
    ],
    period_id: periods[2].id,
    source: "ar_invoice",
    source_id: "inv-00000000-0000-7000-8000-000000000001",
    status: "posted",
    created_at: "2026-10-12T04:00:00Z",
  },
];

type CashAccount = {
  id: string;
  kind: "bank" | "e_wallet" | "cash";
  name: string;
  bank_name: string | null;
  account_number: string | null;
  currency: string;
  gl_account_id: string;
  status: "active" | "archived";
  created_at: string;
};

const cashAccounts: CashAccount[] = [
  {
    id: "cash-00000000-0000-7000-8000-000000000001",
    kind: "bank",
    name: "BCA Operasional",
    bank_name: "BCA",
    account_number: "1234567890",
    currency: "IDR",
    gl_account_id: accounts[3].id,
    status: "active",
    created_at: "2026-09-01T02:00:00Z",
  },
  {
    id: "cash-00000000-0000-7000-8000-000000000002",
    kind: "cash",
    name: "Kas kecil",
    bank_name: null,
    account_number: null,
    currency: "IDR",
    gl_account_id: accounts[2].id,
    status: "active",
    created_at: "2026-09-01T02:00:00Z",
  },
];

/** Entries of this month, so a cash account's page has movements whenever it is opened. */
function addCashMovements() {
  const month = new Date().toISOString().slice(0, 8);
  const add = (
    number: number,
    description: string,
    debit: Account,
    credit: Account,
    amount: string,
  ) =>
    entries.push({
      id: `jen-00000000-0000-7000-8000-${String(number).padStart(12, "0")}`,
      number: `JE-2026-${String(number).padStart(4, "0")}`,
      date: `${month}01`,
      description,
      currency: "IDR",
      lines: [
        { account_id: debit.id, description: null, debit: amount, credit: "0.00" },
        { account_id: credit.id, description: null, debit: "0.00", credit: amount },
      ],
      period_id: periods[4].id,
      source: "manual",
      source_id: null,
      status: "posted",
      created_at: `${month}01T0${number}:00:00Z`,
    });
  add(3, "Penjualan tunai", accounts[3], accounts[7], "2500000.00");
  add(4, "Pengisian kas kecil", accounts[2], accounts[3], "750000.00");
  add(5, "Bayar listrik", accounts[9], accounts[3], "425000.00");
}
addCashMovements();

/** A cash account with the balance of its ledger account, as the service answers it. */
function withBalance(cashAccount: CashAccount) {
  const day = new Date().toISOString().slice(0, 10);
  let balance = 0n;
  for (const entry of entries) {
    if (entry.date > day) continue;
    for (const line of entry.lines) {
      if (line.account_id === cashAccount.gl_account_id) {
        balance += cents(line.debit) - cents(line.credit);
      }
    }
  }
  const abs = balance < 0n ? -balance : balance;
  const sign = balance < 0n ? "-" : "";
  return {
    ...cashAccount,
    balance: `${sign}${abs / 100n}.${String(abs % 100n).padStart(2, "0")}`,
  };
}

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

const ok = (data: unknown, status = 200) => json(status, { data, meta: {} });

const fail = (
  status: number,
  message: string,
  details?: { field: string | null; message: string }[],
) => json(status, { error: { message, request_id: "mock", ...(details ? { details } : {}) } });

function page<T>(rows: T[], params: URLSearchParams) {
  const perPage = Number(params.get("per_page")) || 25;
  const number = Number(params.get("page")) || 1;
  return json(200, {
    data: rows.slice((number - 1) * perPage, number * perPage),
    meta: {
      pagination: {
        page: number,
        per_page: perPage,
        total_items: rows.length,
        total_pages: Math.ceil(rows.length / perPage),
        self: "",
        first: null,
        prev: null,
        next: null,
        last: null,
      },
    },
  });
}

/** Cursor paging: the cursor is the offset of the next row. */
function cursorPage<T>(rows: T[], params: URLSearchParams) {
  const limit = Number(params.get("limit")) || 50;
  const start = Number(params.get("cursor")) || 0;
  const end = start + limit;
  return json(200, {
    data: rows.slice(start, end),
    meta: {
      pagination: {
        next_cursor: end < rows.length ? String(end) : null,
        has_more: end < rows.length,
        limit,
        self: "",
        next: null,
      },
    },
  });
}

const cents = (value: string) => {
  const [whole = "0", fraction = ""] = value.split(".");
  return BigInt(whole) * 100n + BigInt(fraction.padEnd(2, "0").slice(0, 2));
};

function reverse(entry: Entry): Entry {
  const reversing: Entry = {
    ...entry,
    id: uuid("jen"),
    number: `JE-2026-${String(entries.length + 1).padStart(4, "0")}`,
    date: new Date().toISOString().slice(0, 10),
    description: `Reversal of ${entry.number}`,
    lines: entry.lines.map((line) => ({ ...line, debit: line.credit, credit: line.debit })),
    status: "posted",
    created_at: new Date().toISOString(),
  };
  entry.status = "reversed";
  entries.push(reversing);
  return reversing;
}

export const mockApiFetch: ExtensionApiFetch = async (path, init) => {
  const url = new URL(path, window.location.origin);
  const method = init?.method ?? "GET";
  const body = typeof init?.body === "string" ? JSON.parse(init.body) : {};
  const parts = url.pathname.split("/").filter(Boolean).map(decodeURIComponent);
  const params = url.searchParams;

  if (parts[1] === "iam" && parts[2] === "tenant" && method === "GET") {
    return ok({
      id: "ten-00000000-0000-7000-8000-000000000001",
      name: "PT Contoh",
      base_currency: "IDR",
      timezone: "Asia/Jakarta",
      completeness: "complex",
    });
  }

  // /v1/accounting/accounts[/{id}]
  if (parts[1] === "accounting" && parts[2] === "accounts") {
    const id = parts[3];
    if (!id) {
      if (method === "GET") {
        const type = params.get("type");
        return page(
          accounts.filter((row) => !type || row.type === type),
          params,
        );
      }
      if (method === "POST") {
        if (accounts.some((row) => row.code === body.code)) return fail(409, "Code taken.");
        const parent = body.parent_id ? accounts.find((row) => row.id === body.parent_id) : null;
        if (body.parent_id && !parent) return fail(422, "Unknown parent.");
        if (parent && (parent.type !== body.type || parent.is_postable)) {
          return fail(422, "The parent must be a header account of the same type.");
        }
        const created: Account = {
          ...account(0, body.code, body.name, body.type, null, body.is_postable ?? true),
          id: uuid("acc"),
          description: body.description ?? null,
          parent_id: body.parent_id ?? null,
          created_at: new Date().toISOString(),
        };
        accounts.push(created);
        return ok(created, 201);
      }
    }
    const found = accounts.find((row) => row.id === id);
    if (!found) return fail(404, "No such account.");
    if (method === "GET") return ok(found);
    if (method === "PATCH") {
      if ("name" in body) found.name = String(body.name).trim();
      if ("description" in body) found.description = body.description;
      if ("parent_id" in body) found.parent_id = body.parent_id;
      if ("is_postable" in body) found.is_postable = body.is_postable;
      return ok(found);
    }
    if (method === "DELETE") {
      if (accounts.some((row) => row.parent_id === found.id && row.status === "active")) {
        return fail(409, "The account still has active accounts below it.");
      }
      found.status = "archived";
      return new Response(null, { status: 204 });
    }
  }

  // /v1/cash/accounts[/{id}]
  if (parts[1] === "cash" && parts[2] === "accounts") {
    const id = parts[3];
    if (!id) {
      if (method === "GET") {
        const status = params.get("status");
        return page(
          cashAccounts
            .filter((row) => !status || row.status === status)
            .sort((a, b) => a.name.localeCompare(b.name))
            .map(withBalance),
          params,
        );
      }
      if (method === "POST") {
        const ledger = accounts.find((row) => row.id === body.gl_account_id);
        if (!ledger || !ledger.is_postable || ledger.status !== "active") {
          return fail(422, "The ledger account must be an active account that accepts postings.");
        }
        if (ledger.type !== "asset") {
          return fail(422, "The ledger account must be an asset account.");
        }
        if (cashAccounts.some((row) => row.gl_account_id === ledger.id)) {
          return fail(409, "Another cash account already follows this ledger account.");
        }
        const isBank = body.kind === "bank";
        const created: CashAccount = {
          id: uuid("cash"),
          kind: body.kind,
          name: String(body.name).trim(),
          bank_name: isBank ? body.bank_name : null,
          account_number: isBank ? body.account_number : null,
          currency: "IDR",
          gl_account_id: ledger.id,
          status: "active",
          created_at: new Date().toISOString(),
        };
        cashAccounts.push(created);
        return ok(withBalance(created), 201);
      }
    }
    const found = cashAccounts.find((row) => row.id === id);
    if (!found) return fail(404, "No such cash account.");
    if (method === "GET") return ok(withBalance(found));
    if (method === "PATCH") {
      if ("name" in body) found.name = String(body.name).trim();
      if ("bank_name" in body) found.bank_name = body.bank_name;
      if ("account_number" in body) found.account_number = body.account_number;
      if ("status" in body) found.status = body.status;
      return ok(withBalance(found));
    }
  }

  // /v1/gl/journal-entries[/{id}[/reverse]]
  if (parts[1] === "gl" && parts[2] === "journal-entries") {
    const id = parts[3];
    if (!id) {
      if (method === "GET") {
        const rows = entries
          .filter(
            (row) =>
              (!params.get("source") || row.source === params.get("source")) &&
              (!params.get("account_id") ||
                row.lines.some((line) => line.account_id === params.get("account_id"))) &&
              (!params.get("date_from") || row.date >= params.get("date_from")!) &&
              (!params.get("date_to") || row.date <= params.get("date_to")!),
          )
          .sort((a, b) => b.created_at.localeCompare(a.created_at));
        return cursorPage(rows, params);
      }
      if (method === "POST") {
        if (body.currency !== "IDR") {
          return fail(422, "The entry must be in the base currency (currency_mismatch).");
        }
        let debit = 0n;
        let credit = 0n;
        for (const line of body.lines ?? []) {
          if (!accounts.find((row) => row.id === line.account_id && row.is_postable)) {
            return fail(422, "Unknown or non-postable account.");
          }
          debit += cents(line.debit);
          credit += cents(line.credit);
        }
        if (debit !== credit) return fail(422, "Total debits must equal total credits.");
        const created: Entry = {
          id: uuid("jen"),
          number: `JE-2026-${String(entries.length + 1).padStart(4, "0")}`,
          date: body.date,
          description: body.description,
          currency: body.currency,
          lines: body.lines,
          period_id: periods[2].id,
          source: "manual",
          source_id: null,
          status: "posted",
          created_at: new Date().toISOString(),
        };
        entries.push(created);
        return ok(created, 201);
      }
    }
    const found = entries.find((row) => row.id === id);
    if (!found) return fail(404, "No such journal entry.");
    if (method === "GET" && !parts[4]) return ok(found);
    if (method === "POST" && parts[4] === "reverse") {
      if (found.status === "reversed") return fail(409, "The entry is already reversed.");
      if (found.source !== "manual") return fail(409, "The entry came from another document.");
      return ok(reverse(found), 201);
    }
  }

  // /v1/gl/periods, /v1/gl/periods/{id}/close
  if (parts[1] === "gl" && parts[2] === "periods") {
    if (!parts[3] && method === "GET") return page(periods, params);
    const found = periods.find((row) => row.id === parts[3]);
    if (!found) return fail(404, "No such period.");
    if (parts[4] === "close" && method === "POST") {
      if (found.status === "closed") return fail(409, "The period is already closed.");
      if (periods.some((row) => row.start_date < found.start_date && row.status === "open")) {
        return fail(422, "An earlier period is still open. Close it first.");
      }
      found.status = "closed";
      found.closed_at = new Date().toISOString();
      return ok(found);
    }
  }

  return fail(404, "Not mocked");
};
