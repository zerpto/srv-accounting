import { BuildingLibraryIcon, CheckIcon, PlusIcon } from "@heroicons/react/20/solid";
import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import type { CashAccount } from "@zerpto/sdk";
import {
  Alert,
  Button,
  DetailMeta,
  DocAside,
  DocAsideSection,
  DocBody,
  DocCard,
  DocFigure,
  HeroNameField,
  PageContainer,
  type RichOption,
  RichPicker,
  RowMenu,
  TextField,
  TextLink,
} from "@zerpto/ui";
import { useMemo, useState } from "react";
import { Controller, type UseFormReturn, useForm, useWatch } from "react-hook-form";
import { toast } from "sonner";
import { useAccounts } from "../../api/accounts";
import {
  CASH_ACCOUNTS,
  createCashAccount,
  updateCashAccount,
  useCashAccounts,
} from "../../api/cash-accounts";
import { invalidateResource } from "../../api/query";
import { useBaseCurrency } from "../../api/tenant";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import { postableOptions } from "../../lib/account-tree";
import { BANKS } from "../../lib/banks";
import {
  CASH_KINDS,
  cashAccountRefusal,
  cashAccountToBody,
  cashAccountToUpdate,
  cashAccountToValues,
  createCashAccountSchema,
  emptyCashAccount,
  TEXT_MAX_LENGTH,
  type CashAccountValues,
  type CashKind,
} from "../../lib/cash-account-form-values";
import { applyActionError, newIdempotencyKey, shouldRotateIdempotencyKey } from "../../lib/forms";
import { accountLabel, useFormatAmount } from "../../lib/format";
import { useBackTarget } from "../../lib/use-back-target";
import { useBreadcrumbs } from "../../lib/use-breadcrumbs";
import { accountAccess } from "../../permissions";
import { paths } from "../../router";
import { CardTabs } from "./card-tabs";
import { IconTile } from "./icon-tile";
import { KIND_ICON } from "./kind";
import { CashStatusBadge } from "./status-badge";
import { useArchiveCashAccount } from "./use-archive";

/** The bank picker's last option: a bank that is not in the list, typed in. */
const OTHER_BANK = "__other";

type Form = UseFormReturn<CashAccountValues>;

/**
 * A new cash account (no `account`) or an existing one. The account's name is the page. What the
 * API can't change (kind, ledger account, currency) is plain text when editing.
 */
export function CashAccountForm({ account }: { account?: CashAccount }) {
  const { t: messages, navigate } = useHost();
  const t = messages.cash;
  const tc = messages.common;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  const back = useBackTarget(paths.cashAccounts, account && paths.cashAccount(account.id));
  const [key, setKey] = useState(newIdempotencyKey);
  const [formError, setFormError] = useState<string | null>(null);
  const ledger = useAccounts();
  const cashAccounts = useCashAccounts();
  const baseCurrency = useBaseCurrency().currency;
  const formatAmount = useFormatAmount();
  // The same "…" menu as on the account's page: archive or restore.
  const { menuFor, dialog } = useArchiveCashAccount();

  useBreadcrumbs([
    { label: t.title, href: paths.cashAccounts },
    ...(account
      ? [{ label: account.name, href: paths.cashAccount(account.id) }, { label: tc.edit }]
      : [{ label: t.createTitle }]),
  ]);

  // The other cash accounts, and which follows each ledger account, archived ones included.
  const others = useMemo(
    () => (cashAccounts.data ?? []).filter((other) => other.id !== account?.id),
    [cashAccounts.data, account?.id],
  );
  const linked = useMemo(
    () => new Map(others.map((other) => [other.glAccountId, other.name])),
    [others],
  );
  const schema = useMemo(
    () => createCashAccountSchema(messages, account ? new Map() : linked),
    [messages, account, linked],
  );

  const form = useForm<CashAccountValues>({
    resolver: zodResolver(schema),
    defaultValues: account ? cashAccountToValues(account) : emptyCashAccount,
  });
  const {
    register,
    control,
    handleSubmit,
    setError,
    formState: { errors, isSubmitting, dirtyFields },
  } = form;
  const [kind, bankName, accountNumber, glAccountId] = useWatch({
    control,
    name: ["kind", "bankName", "accountNumber", "glAccountId"],
  });
  const picked = ledger.byId.get(glAccountId);
  // A new account is in the tenant's base currency; an existing one says its own.
  const currency = account?.currency ?? baseCurrency;

  async function onSubmit(values: CashAccountValues) {
    setFormError(null);
    const result = account
      ? await updateCashAccount(account.id, cashAccountToUpdate(values, dirtyFields))
      : await createCashAccount(cashAccountToBody(values), key);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      const refusal = account ? null : cashAccountRefusal(result);
      if (refusal?.field) {
        setError(refusal.field, { type: "server", message: t.refusals[refusal.reason] });
        return;
      }
      setFormError(
        refusal
          ? t.refusals[refusal.reason]
          : applyActionError(result, errorMessage(result), setError, {
              name: "name",
              bank_name: "bankName",
              account_number: "accountNumber",
              gl_account_id: "glAccountId",
            }),
      );
      return;
    }
    await invalidateResource(queryClient, CASH_ACCOUNTS);
    toast.success((account ? t.saved : t.created)(result.data.name));
    if (account) back.go();
    else navigate(paths.cashAccount(result.data.id), { replace: true });
  }

  const quiet = [
    t.kindNames[kind],
    account ? tc.edit : t.createTitle,
    kind === "bank" ? [bankName, accountNumber.trim()].filter(Boolean).join(" ") : "",
    currency,
  ];

  return (
    <>
      <form noValidate onSubmit={handleSubmit(onSubmit, () => toast.error(t.check))}>
        <PageContainer className="mx-auto max-w-[90rem] pt-8">
          <h1 className="sr-only">{account ? account.name : t.createTitle}</h1>
          <div className="px-1 pt-4 pb-4 sm:pt-8 sm:pb-6">
            <HeroNameField
              label={t.name}
              placeholder={t.namePlaceholder[kind]}
              autoFocus={!account}
              error={errors.name?.message}
              {...register("name")}
            />
            {/* Record actions sit top right, at the end of this line; the bottom bar is for the form. */}
            <div className="mt-3 flex items-center gap-3">
              <p className="min-w-0 flex-1 truncate text-sm text-zinc-500 dark:text-zinc-400">
                {quiet.filter(Boolean).join(" · ")}
              </p>
              {account && (
                <>
                  <CashStatusBadge status={account.status} />
                  <RowMenu label={tc.actions} items={menuFor(account)} />
                </>
              )}
            </div>
            <div className="mt-6 grid grid-cols-2 gap-x-6 gap-y-4 sm:grid-cols-4">
              {account && (
                <DocFigure
                  label={t.balance}
                  value={formatAmount(account.balance, account.currency)}
                />
              )}
              <DocFigure label={t.currency} value={currency ?? "—"} />
              <DocFigure label={t.ledger} value={picked?.code ?? "—"} />
            </div>
          </div>

          {formError && <Alert className="mb-4">{formError}</Alert>}

          <DocBody
            main={<DetailsCard form={form} account={account} others={others} />}
            aside={<LedgerPanel form={form} account={account} linked={linked} />}
          />

          <div className="sticky bottom-0 z-20 -mx-2 mt-4 flex items-center justify-end gap-2 rounded-t-xl border-x border-t border-zinc-200 bg-zinc-50/70 px-4 py-3 backdrop-blur-xl dark:border-white/10 dark:bg-zinc-900/60">
            <Button variant="secondary" onClick={back.go} disabled={isSubmitting}>
              {tc.cancel}
            </Button>
            <Button type="submit" loading={isSubmitting}>
              <CheckIcon aria-hidden="true" className="size-4" />
              {account ? tc.save : t.createSubmit}
            </Button>
          </div>
        </PageContainer>
      </form>
      {/* Outside the form, so the dialog's buttons never submit it. */}
      {dialog}
    </>
  );
}

/**
 * What the account is. New: a tab per kind, the selected tab's panel holding that kind's fields.
 * Edit: the kind as plain text, then its fields.
 */
function DetailsCard({
  form,
  account,
  others,
}: {
  form: Form;
  account?: CashAccount;
  others: CashAccount[];
}) {
  const t = useHost().t.cash;
  const { control, setValue } = form;
  const kind = useWatch({ control, name: "kind" });
  const fields = (value: CashKind) =>
    value === "bank" ? <BankFields form={form} others={others} /> : null;

  if (account) {
    return (
      <DocCard title={t.account}>
        <div className="flex flex-col gap-4">
          <div>
            <dl>
              <DetailMeta label={t.kind}>{t.kindNames[account.kind]}</DetailMeta>
            </dl>
            <p className="mt-2 text-xs text-zinc-500 dark:text-zinc-400">{t.kindFixed}</p>
          </div>
          {fields(account.kind)}
        </div>
      </DocCard>
    );
  }

  return (
    <DocCard title={t.account} bodyClassName="">
      <CardTabs<CashKind>
        value={kind}
        onChange={(value) => setValue("kind", value)}
        tabs={CASH_KINDS.map((value) => ({
          id: value,
          label: t.kindNames[value],
          icon: KIND_ICON[value],
          panel: (
            <div className="flex flex-col gap-4">
              <p className="text-sm text-zinc-500 dark:text-zinc-400">{t.kindHint[value]}</p>
              {fields(value)}
            </div>
          ),
        }))}
      />
    </DocCard>
  );
}

/** A bank account's bank, picked from the list or typed, and its number. */
function BankFields({ form, others }: { form: Form; others: CashAccount[] }) {
  const t = useHost().t.cash;
  const {
    control,
    register,
    formState: { errors },
  } = form;
  const bankName = useWatch({ control, name: "bankName" });
  // A bank that is not in the list is typed in.
  const [otherBank, setOtherBank] = useState(
    () => Boolean(bankName) && !BANKS.some((bank) => bank.name === bankName),
  );

  const options: RichOption[] = [
    ...BANKS.map((bank) => {
      const ours = others.filter((a) => a.kind === "bank" && a.bankName === bank.name);
      return {
        value: bank.name,
        title: bank.name,
        code: bank.code,
        subtitle: bank.full,
        media: <IconTile icon={BuildingLibraryIcon} tone="brand" />,
        details: ours.length
          ? [t.oursAtBank(ours.length, ours.map((a) => a.name).join(", "))]
          : undefined,
      };
    }),
    {
      value: OTHER_BANK,
      title: t.otherBank,
      subtitle: t.otherBankHint,
      media: <IconTile icon={PlusIcon} />,
    },
  ];

  return (
    <>
      <Controller
        name="bankName"
        control={control}
        render={({ field, fieldState }) => (
          <RichPicker
            size="md"
            label={t.bank}
            value={otherBank ? OTHER_BANK : field.value}
            onChange={(value) => {
              setOtherBank(value === OTHER_BANK);
              field.onChange(value === OTHER_BANK ? "" : value);
            }}
            options={options}
            placeholder={t.bankPlaceholder}
            emptyText={t.noBank}
            error={otherBank ? undefined : fieldState.error?.message}
          />
        )}
      />
      {otherBank && (
        <TextField
          label={t.otherBankName}
          autoFocus
          maxLength={TEXT_MAX_LENGTH}
          error={errors.bankName?.message}
          {...register("bankName")}
        />
      )}
      <div className="grid items-start gap-3 sm:grid-cols-2">
        <TextField
          label={t.accountNumber}
          inputMode="numeric"
          hint={t.numberHint}
          maxLength={TEXT_MAX_LENGTH}
          error={errors.accountNumber?.message}
          {...register("accountNumber")}
        />
      </div>
    </>
  );
}

/** The side panel: the ledger account that keeps the balance, and the currency. */
function LedgerPanel({
  form,
  account,
  linked,
}: {
  form: Form;
  account?: CashAccount;
  /** Ledger account id to the name of the cash account that follows it. */
  linked: ReadonlyMap<string, string>;
}) {
  const { t: messages, permissions } = useHost();
  const t = messages.cash;
  const ledger = useAccounts();
  const baseCurrency = useBaseCurrency().currency;
  const currency = account?.currency ?? baseCurrency;

  const options: RichOption[] = postableOptions(ledger.rows).flatMap((option) => {
    const row = ledger.byId.get(option.value);
    if (row?.type !== "asset") return [];
    const other = linked.get(row.id);
    return {
      value: row.id,
      title: row.name,
      code: row.code,
      tag: other
        ? { label: t.ledgerLinkedTo(other), tone: "warning" as const }
        : { label: t.free, tone: "success" as const },
    };
  });
  const found = account && ledger.byId.get(account.glAccountId);

  return (
    <DocAside title={t.settings}>
      <DocAsideSection title={t.ledger}>
        <div className="flex flex-col gap-3">
          {account ? (
            <dl>
              <DetailMeta label={t.ledger}>{found ? accountLabel(found) : "—"}</DetailMeta>
            </dl>
          ) : (
            <>
              <p className="text-sm text-zinc-500 dark:text-zinc-400">{t.ledgerNote}</p>
              {ledger.isError && <Alert>{t.ledgerUnavailable}</Alert>}
              <Controller
                name="glAccountId"
                control={form.control}
                render={({ field, fieldState }) => (
                  <RichPicker
                    size="md"
                    label={t.ledger}
                    value={field.value}
                    onChange={field.onChange}
                    options={options}
                    placeholder={t.ledgerPlaceholder}
                    emptyText={t.ledgerEmpty}
                    error={fieldState.error?.message}
                    hint={t.ledgerHint}
                  />
                )}
              />
              {accountAccess(permissions).manage && (
                <div>
                  <TextLink href={paths.newAccount} variant="ghost" size="sm">
                    <PlusIcon aria-hidden="true" className="size-4" />
                    {t.newLedger}
                  </TextLink>
                </div>
              )}
            </>
          )}
          <div>
            <dl>
              <DetailMeta label={t.currency}>{currency ?? "—"}</DetailMeta>
            </dl>
            <p className="mt-0.5 text-xs text-zinc-500 dark:text-zinc-400">
              {account ? t.ledgerFixed : t.currencyNote}
            </p>
          </div>
        </div>
      </DocAsideSection>
    </DocAside>
  );
}
