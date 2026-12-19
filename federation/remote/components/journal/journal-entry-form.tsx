import { PlusIcon, TrashIcon } from "@heroicons/react/20/solid";
import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import {
  Alert,
  Button,
  ComboboxField,
  DateField,
  PageContainer,
  PageFooter,
  PageHeader,
  Section,
  TextField,
} from "@zerpto/ui";
import { useMemo, useState } from "react";
import { Controller, useFieldArray, useForm } from "react-hook-form";
import { toast } from "sonner";
import { useAccounts } from "../../api/accounts";
import { useBaseCurrency } from "../../api/tenant";
import { createJournalEntry, JOURNAL_ENTRIES } from "../../api/journal";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import { fromUnits } from "../../lib/decimal";
import { useFormatAmount } from "../../lib/format";
import { applyActionError, newIdempotencyKey, shouldRotateIdempotencyKey } from "../../lib/forms";
import {
  createJournalEntrySchema,
  emptyJournalEntry,
  journalEntryToBody,
  journalTotals,
  type JournalEntryValues,
  newJournalLine,
} from "../../lib/journal-form-values";
import { postableOptions } from "../../lib/account-tree";
import { useBackTarget } from "../../lib/use-back-target";
import { paths } from "../../router";

/** A manual journal entry: header fields, and lines that must balance before it can be posted. */
export function JournalEntryForm() {
  const { t: messages, navigate } = useHost();
  const t = messages.journal;
  const tc = messages.common;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  const formatAmount = useFormatAmount();
  const back = useBackTarget(paths.journal, undefined);
  const [key, setKey] = useState(newIdempotencyKey);
  const [formError, setFormError] = useState<string | null>(null);
  const schema = useMemo(() => createJournalEntrySchema(messages.validation), [messages]);
  const accounts = useAccounts();
  const base = useBaseCurrency();
  const options = useMemo(() => postableOptions(accounts.rows), [accounts.rows]);
  const {
    register,
    control,
    watch,
    handleSubmit,
    setError,
    formState: { errors, isSubmitting },
  } = useForm<JournalEntryValues>({
    resolver: zodResolver(schema),
    defaultValues: emptyJournalEntry(),
  });
  const { fields, append, remove } = useFieldArray({ control, name: "lines" });
  const lines = watch("lines");
  const currency = base.currency;
  const totals = journalTotals(lines);
  const balanced = totals.difference === 0n && totals.debit > 0n;
  const money = (units: bigint) => formatAmount(fromUnits(units), currency ?? "");

  async function onSubmit(values: JournalEntryValues) {
    setFormError(null);
    // The submit button is disabled until the base currency is known.
    if (!currency) return;
    const result = await createJournalEntry(journalEntryToBody(values, currency), key);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      // currency_mismatch, entry_unbalanced, invalid_line, unknown_account, account_not_postable, period_closed: the
      // API's message says which; a detail on `lines.N.field` lands on that line.
      setFormError(
        applyActionError(result, errorMessage(result), setError, {
          date: "date",
          description: "description",
        }),
      );
      return;
    }
    await invalidateResource(queryClient, JOURNAL_ENTRIES);
    toast.success(t.posted(result.data.number));
    navigate(paths.entry(result.data.id));
  }

  return (
    <PageContainer>
      <form noValidate onSubmit={handleSubmit(onSubmit)}>
        <PageHeader title={t.createTitle} description={t.createBody} />
        {formError && <Alert>{formError}</Alert>}
        {accounts.isError && <Alert>{t.accountsUnavailable}</Alert>}
        {base.isError && (
          <Alert>
            {t.currencyUnavailable}{" "}
            <button type="button" className="underline" onClick={() => base.refetch()}>
              {tc.retry}
            </button>
          </Alert>
        )}

        <Section.Wrapper>
          <Section>
            <Section.Content>
              <div className="grid gap-3.5 sm:grid-cols-3">
                <Controller
                  control={control}
                  name="date"
                  render={({ field }) => (
                    <DateField
                      label={t.date}
                      autoFocus
                      error={errors.date?.message}
                      name={field.name}
                      value={field.value}
                      onChange={field.onChange}
                      onBlur={field.onBlur}
                      ref={field.ref}
                    />
                  )}
                />
                <TextField
                  label={t.currency}
                  hint={t.currencyHint}
                  readOnly
                  value={currency ?? ""}
                  placeholder={base.isPending ? tc.loadingMore : "—"}
                />
                <div className="sm:col-span-3">
                  <TextField
                    label={t.entryDescription}
                    error={errors.description?.message}
                    {...register("description")}
                  />
                </div>
              </div>
            </Section.Content>
          </Section>

          <Section title={t.lines} subtitle={t.linesBody}>
            <Section.Content className="space-y-3">
              <div className="hidden grid-cols-[minmax(0,2fr)_minmax(0,1.5fr)_8rem_8rem_2rem] gap-2 text-xs font-medium text-zinc-500 md:grid dark:text-zinc-400">
                <span>{t.lineAccount}</span>
                <span>{t.lineDescription}</span>
                <span className="text-right">{t.debit}</span>
                <span className="text-right">{t.credit}</span>
                <span />
              </div>
              {fields.map((field, index) => {
                const lineErrors = errors.lines?.[index];
                return (
                  <div
                    key={field.id}
                    className="grid items-start gap-2 md:grid-cols-[minmax(0,2fr)_minmax(0,1.5fr)_8rem_8rem_2rem]"
                  >
                    <Controller
                      name={`lines.${index}.accountId`}
                      control={control}
                      render={({ field: accountField }) => (
                        <ComboboxField
                          label={t.lineAccount}
                          compact
                          value={accountField.value}
                          onChange={accountField.onChange}
                          options={options}
                          loading={accounts.isPending}
                          placeholder={t.lineAccountPlaceholder}
                          emptyText={t.lineAccountEmpty}
                          error={lineErrors?.accountId?.message}
                        />
                      )}
                    />
                    <TextField
                      label={t.lineDescription}
                      compact
                      placeholder={t.lineDescription}
                      {...register(`lines.${index}.description`)}
                    />
                    <TextField
                      label={t.debit}
                      compact
                      align="right"
                      inputMode="decimal"
                      placeholder={t.debit}
                      error={lineErrors?.debit?.message}
                      {...register(`lines.${index}.debit`)}
                    />
                    <TextField
                      label={t.credit}
                      compact
                      align="right"
                      inputMode="decimal"
                      placeholder={t.credit}
                      error={lineErrors?.credit?.message}
                      {...register(`lines.${index}.credit`)}
                    />
                    <Button
                      variant="ghost"
                      aria-label={t.removeLine}
                      disabled={fields.length <= 2}
                      onClick={() => remove(index)}
                    >
                      <TrashIcon aria-hidden="true" className="size-4" />
                    </Button>
                  </div>
                );
              })}
              <Button variant="secondary" onClick={() => append(newJournalLine())}>
                <PlusIcon aria-hidden="true" className="size-5" />
                {t.addLine}
              </Button>
              {errors.lines?.message && <Alert>{errors.lines.message}</Alert>}
              {errors.lines?.root?.message && <Alert>{errors.lines.root.message}</Alert>}

              <dl className="ml-auto grid max-w-sm grid-cols-2 gap-x-6 gap-y-1 text-sm tabular-nums">
                <dt>{t.totalDebit}</dt>
                <dd className="text-right">{money(totals.debit)}</dd>
                <dt>{t.totalCredit}</dt>
                <dd className="text-right">{money(totals.credit)}</dd>
                <dt className="font-semibold">{t.difference}</dt>
                <dd className="text-right font-semibold">
                  {money(totals.difference < 0n ? -totals.difference : totals.difference)}
                </dd>
              </dl>
              <p
                role="status"
                className={
                  balanced
                    ? "text-accent-700 dark:text-accent-300 text-right text-sm"
                    : "text-right text-sm text-zinc-500 dark:text-zinc-400"
                }
              >
                {balanced ? t.balanced : t.unbalanced}
              </p>
            </Section.Content>
          </Section>
        </Section.Wrapper>

        <PageFooter>
          <Button variant="secondary" onClick={back.go} disabled={isSubmitting}>
            {tc.cancel}
          </Button>
          <Button type="submit" loading={isSubmitting} disabled={!balanced || !currency}>
            {isSubmitting ? t.posting : t.post}
          </Button>
        </PageFooter>
      </form>
    </PageContainer>
  );
}
