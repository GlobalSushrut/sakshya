/**
 * SWR hooks for Objects (Evidence)
 */

import useSWR from "swr";
import useSWRMutation from "swr/mutation";
import { getCaseObjects, getObject, uploadObject } from "@/lib/api/client";
import type { EvidenceObject, AddObjectResult } from "@/lib/api/types";

/**
 * Fetch all objects for a case
 */
export function useCaseObjects(caseId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<EvidenceObject[]>(
    caseId ? `case:${caseId}:objects` : null,
    caseId ? () => getCaseObjects(caseId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    objects: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Fetch a single object
 */
export function useObject(caseId: string | null, objectId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<EvidenceObject>(
    caseId && objectId ? `case:${caseId}:object:${objectId}` : null,
    caseId && objectId ? () => getObject(caseId, objectId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    object: data,
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

/**
 * Upload object mutation
 */
export function useUploadObject(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    AddObjectResult,
    Error,
    string,
    { file: File; canonicalName?: string; folderPath?: string; occurredAt?: string }
  >(
    caseId ? `case:${caseId}:objects` : `case:_disabled:objects`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return uploadObject(caseId, arg.file, arg.canonicalName, arg.folderPath, arg.occurredAt);
    }
  );

  return {
    uploadObject: caseId ? trigger : undefined,
    isUploading: isMutating,
    error,
  };
}
