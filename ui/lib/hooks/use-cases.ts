/**
 * SWR hooks for Cases
 */

import useSWR from "swr";
import useSWRMutation from "swr/mutation";
import { listCases, getCase, createCase, updateCase } from "@/lib/api/client";
import type { Case, CreateCaseRequest, CreateCaseResult, UpdateCaseRequest, UpdateCaseResult } from "@/lib/api/types";

// ─────────────────────────────────────────────────────────────────────────────
// Fetchers
// ─────────────────────────────────────────────────────────────────────────────

const casesFetcher = () => listCases();
const caseFetcher = (_key: string, { arg }: { arg: string }) => getCase(arg);

// ─────────────────────────────────────────────────────────────────────────────
// Hooks
// ─────────────────────────────────────────────────────────────────────────────

/**
 * Fetch all cases
 */
export function useCases() {
  const { data, error, isLoading, mutate } = useSWR<Case[]>("cases", casesFetcher, {
    revalidateOnFocus: false,
    dedupingInterval: 5000,
  });

  return {
    cases: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Fetch a single case by ID
 */
export function useCase(caseId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<Case>(
    caseId ? `case:${caseId}` : null,
    caseId ? () => getCase(caseId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    case: data,
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Create a new case mutation
 */
export function useCreateCase() {
  const { trigger, isMutating, error } = useSWRMutation<
    CreateCaseResult,
    Error,
    string,
    CreateCaseRequest
  >("cases", async (_key, { arg }) => createCase(arg));

  return {
    createCase: trigger,
    isCreating: isMutating,
    error,
  };
}

/**
 * Update a case (title and/or status) mutation
 */
export function useUpdateCase(caseId: string) {
  const { trigger, isMutating, error } = useSWRMutation<
    UpdateCaseResult,
    Error,
    string,
    UpdateCaseRequest
  >(
    `case:${caseId}:update`,
    async (_key, { arg }) => updateCase(caseId, arg)
  );

  return {
    updateCase: trigger,
    isUpdating: isMutating,
    error,
  };
}
