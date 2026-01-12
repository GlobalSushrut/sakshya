/**
 * SWR hooks for Exports
 */

import useSWR from "swr";
import useSWRMutation from "swr/mutation";
import { getCaseExports, getExport, generateExport } from "@/lib/api/client";
import type { Export, GenerateExportRequest, GenerateExportResult } from "@/lib/api/types";

/**
 * Fetch all exports for a case
 */
export function useCaseExports(caseId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<Export[]>(
    caseId ? `case:${caseId}:exports` : null,
    caseId ? () => getCaseExports(caseId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    exports: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Fetch a single export
 */
export function useExport(caseId: string | null, exportId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<Export>(
    caseId && exportId ? `case:${caseId}:export:${exportId}` : null,
    caseId && exportId ? () => getExport(caseId, exportId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    export: data,
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Generate export mutation
 */
export function useGenerateExport(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    GenerateExportResult,
    Error,
    string,
    GenerateExportRequest
  >(
    caseId ? `case:${caseId}:exports` : `case:_disabled:exports`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return generateExport(caseId, arg);
    }
  );

  return {
    generateExport: caseId ? trigger : undefined,
    isGenerating: isMutating,
    error,
  };
}
