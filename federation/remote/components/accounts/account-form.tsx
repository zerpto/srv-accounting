import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import {
  Alert,
  Button,
  PageContainer,
  PageFooter,
  PageHeader,
  Section,
  SelectField,
  SwitchField,
  TextAreaField,
  TextField,
} from "@zerpto/ui";
import { useMemo, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";
import { ACCOUNTS, createAccount, updateAccount, useAccounts } from "../../api/accounts";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import {
  accountToBody,
  accountToUpdate,
  createAccountSchema,
  type AccountValues,
} from "../../lib/account-form-values";
import { parentOptions } from "../../lib/account-tree";
import { applyActionError, newIdempotencyKey, shouldRotateIdempotencyKey } from "../../lib/forms";
import { useBackTarget } from "../../lib/use-back-target";
import { paths } from "../../router";

const TYPES = ["asset", "liability", "equity", "revenue", "expense"] as const;

/** The fields of a new account (no id) or of an existing one (code and type are fixed). */
export function AccountForm({
  accountId,
  initial,
}: {
  accountId?: string;
  initial: AccountValues;
}) {
  const { t: messages } = useHost();
  const t = messages.accounts;
  const tc = messages.common;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  const back = useBackTarget(paths.accounts, undefined);
  const [key, setKey] = useState(newIdempotencyKey);
  const [formError, setFormError] = useState<string | null>(null);
  const schema = useMemo(() => createAccountSchema(messages.validation), [messages]);
  const accounts = useAccounts();
  const {
    register,
    control,
    watch,
    setValue,
    handleSubmit,
    setError,
    formState: { errors, isSubmitting, dirtyFields },
  } = useForm<AccountValues>({ resolver: zodResolver(schema), defaultValues: initial });
  const type = watch("type");
  const parents = useMemo(
    () => (type ? parentOptions(accounts.rows, type, accountId) : []),
    [accounts.rows, type, accountId],
  );

  async function onSubmit(values: AccountValues) {
    setFormError(null);
    const result = accountId
      ? await updateAccount(accountId, accountToUpdate(values, dirtyFields))
      : await createAccount(accountToBody(values), key);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      if (!accountId && result.status === 409) {
        setError(
          "code",
          { type: "server", message: messages.errors.codeTaken },
          { shouldFocus: true },
        );
        return;
      }
      // unknown_parent, parent_type_mismatch, parent_not_group, account_has_postings: the API's
      // message says which, on the field it names or in the form's alert.
      setFormError(
        applyActionError(result, errorMessage(result), setError, {
          code: "code",
          name: "name",
          description: "description",
          type: "type",
          parent_id: "parentId",
          is_postable: "isPostable",
        }),
      );
      return;
    }
    await invalidateResource(queryClient, ACCOUNTS);
    toast.success((accountId ? t.saved : t.created)(result.data.name));
    back.go();
  }

  return (
    <PageContainer>
      <form noValidate onSubmit={handleSubmit(onSubmit)}>
        <PageHeader title={accountId ? t.editTitle : t.createTitle} />
        {formError && <Alert>{formError}</Alert>}

        <Section.Wrapper>
          <Section title={t.details} subtitle={t.detailsBody}>
            <Section.Content>
              <div className="grid gap-3.5 sm:grid-cols-2">
                <TextField
                  label={t.code}
                  hint={accountId ? t.codeLocked : t.codeHint}
                  autoFocus={!accountId}
                  disabled={Boolean(accountId)}
                  error={errors.code?.message}
                  {...register("code")}
                />
                <TextField label={t.name} error={errors.name?.message} {...register("name")} />
                <Controller
                  name="type"
                  control={control}
                  render={({ field }) => (
                    <SelectField<string>
                      label={t.type}
                      hint={accountId ? t.typeLocked : undefined}
                      disabled={Boolean(accountId)}
                      value={field.value}
                      error={errors.type?.message}
                      onChange={(value) => {
                        field.onChange(value);
                        // A parent has to be of the same type.
                        setValue("parentId", "", { shouldDirty: false });
                      }}
                      options={TYPES.map((value) => ({ value, label: t.types[value] }))}
                    />
                  )}
                />
                <Controller
                  name="parentId"
                  control={control}
                  render={({ field }) => (
                    <SelectField<string>
                      label={t.parent}
                      hint={t.parentHint}
                      disabled={!type}
                      value={field.value}
                      onChange={field.onChange}
                      options={[{ value: "", label: t.parentNone }, ...parents]}
                    />
                  )}
                />
              </div>
              <div className="mt-3.5">
                <TextAreaField
                  label={t.descriptionLabel}
                  hint={t.descriptionHint}
                  error={errors.description?.message}
                  {...register("description")}
                />
              </div>
              <div className="mt-3.5">
                <Controller
                  name="isPostable"
                  control={control}
                  render={({ field }) => (
                    <SwitchField
                      label={t.isPostable}
                      description={t.isPostableBody}
                      checked={field.value}
                      onChange={field.onChange}
                    />
                  )}
                />
              </div>
            </Section.Content>
          </Section>
        </Section.Wrapper>

        <PageFooter>
          <Button variant="secondary" onClick={back.go} disabled={isSubmitting}>
            {tc.cancel}
          </Button>
          <Button type="submit" loading={isSubmitting}>
            {isSubmitting ? tc.saving : tc.save}
          </Button>
        </PageFooter>
      </form>
    </PageContainer>
  );
}
