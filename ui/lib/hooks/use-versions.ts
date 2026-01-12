/**
 * SWR hooks for Versions
 */

import useSWR from "swr";
import useSWRMutation from "swr/mutation";
import { getCaseVersions, getVersion, finalizeVersion } from "@/lib/api/client";
import type { Version, FinalizeVersionRequest, FinalizeVersionResult } from "@/lib/api/types";

/**
 * Fetch all versions for a case
 */
export function useCaseVersions(caseId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<Version[]>(
    caseId ? `case:${caseId}:versions` : null,
    caseId ? () => getCaseVersions(caseId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    versions: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Fetch a single version
 */
export function useVersion(caseId: string | null, versionId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<Version>(
    caseId && versionId ? `case:${caseId}:version:${versionId}` : null,
    caseId && versionId ? () => getVersion(caseId, versionId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    version: data,
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Finalize version mutation
 */
export function useFinalizeVersion(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    FinalizeVersionResult,
    Error,
    string,
    FinalizeVersionRequest
  >(
    caseId ? `case:${caseId}:versions` : `case:_disabled:versions`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return finalizeVersion(caseId, arg);
    }
  );

  return {
    finalizeVersion: caseId ? trigger : undefined,
    isFinalizing: isMutating,
    error,
  };
}
