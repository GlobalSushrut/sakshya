/**
 * SWR hooks for Chain of Custody
 */

import useSWR from "swr";
import useSWRMutation from "swr/mutation";
import {
  getCustodyEvents,
  createCustodyEvent,
  getLegalHolds,
  createLegalHold,
  releaseLegalHold,
  getCustodians,
  createCustodian,
  acknowledgeCustodian,
  getEvidenceTags,
  createEvidenceTag,
  deleteEvidenceTag,
  getIntegrityVerifications,
  verifyEvidence,
  verifyCaseIntegrity,
} from "@/lib/api/client";
import type {
  CustodyEvent,
  CreateCustodyEventRequest,
  LegalHold,
  CreateLegalHoldRequest,
  ReleaseLegalHoldRequest,
  Custodian,
  CreateCustodianRequest,
  EvidenceTag,
  CreateEvidenceTagRequest,
  IntegrityVerification,
} from "@/lib/api/types";

// ─────────────────────────────────────────────────────────────────────────────
// Custody Events
// ─────────────────────────────────────────────────────────────────────────────

export function useCustodyEvents(caseId: string | null, evidenceId?: string) {
  const { data, error, isLoading, mutate } = useSWR<CustodyEvent[]>(
    caseId ? `case:${caseId}:custody${evidenceId ? `:${evidenceId}` : ""}` : null,
    caseId ? () => getCustodyEvents(caseId, evidenceId) : null,
    { revalidateOnFocus: false }
  );

  return {
    custodyEvents: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

export function useCreateCustodyEvent(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    { custody_event_id: string; event_id: string },
    Error,
    string,
    CreateCustodyEventRequest
  >(
    caseId ? `case:${caseId}:custody` : `case:_disabled:custody`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return createCustodyEvent(caseId, arg);
    }
  );

  return {
    createCustodyEvent: caseId ? trigger : undefined,
    isCreating: isMutating,
    error,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// Legal Holds
// ─────────────────────────────────────────────────────────────────────────────

export function useLegalHolds(caseId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<LegalHold[]>(
    caseId ? `case:${caseId}:holds` : null,
    caseId ? () => getLegalHolds(caseId) : null,
    { revalidateOnFocus: false }
  );

  return {
    legalHolds: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

export function useCreateLegalHold(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    { hold_id: string; event_id: string },
    Error,
    string,
    CreateLegalHoldRequest
  >(
    caseId ? `case:${caseId}:holds` : `case:_disabled:holds`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return createLegalHold(caseId, arg);
    }
  );

  return {
    createLegalHold: caseId ? trigger : undefined,
    isCreating: isMutating,
    error,
  };
}

export function useReleaseLegalHold(caseId: string | null, holdId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    { event_id: string },
    Error,
    string,
    ReleaseLegalHoldRequest
  >(
    caseId && holdId ? `case:${caseId}:holds:${holdId}:release` : `case:_disabled:holds:release`,
    async (_key, { arg }) => {
      if (!caseId || !holdId) throw new Error("No case ID or hold ID");
      return releaseLegalHold(caseId, holdId, arg);
    }
  );

  return {
    releaseLegalHold: caseId && holdId ? trigger : undefined,
    isReleasing: isMutating,
    error,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// Custodians
// ─────────────────────────────────────────────────────────────────────────────

export function useCustodians(caseId: string | null, holdId?: string) {
  const { data, error, isLoading, mutate } = useSWR<Custodian[]>(
    caseId ? `case:${caseId}:custodians${holdId ? `:${holdId}` : ""}` : null,
    caseId ? () => getCustodians(caseId, holdId) : null,
    { revalidateOnFocus: false }
  );

  return {
    custodians: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

export function useCreateCustodian(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    { custodian_id: string; event_id: string },
    Error,
    string,
    CreateCustodianRequest
  >(
    caseId ? `case:${caseId}:custodians` : `case:_disabled:custodians`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return createCustodian(caseId, arg);
    }
  );

  return {
    createCustodian: caseId ? trigger : undefined,
    isCreating: isMutating,
    error,
  };
}

export function useAcknowledgeCustodian(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    { event_id: string },
    Error,
    string,
    { custodianId: string }
  >(
    caseId ? `case:${caseId}:custodians:acknowledge` : `case:_disabled:custodians:acknowledge`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return acknowledgeCustodian(caseId, arg.custodianId);
    }
  );

  return {
    acknowledgeCustodian: caseId ? trigger : undefined,
    isAcknowledging: isMutating,
    error,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// Evidence Tags
// ─────────────────────────────────────────────────────────────────────────────

export function useEvidenceTags(caseId: string | null, evidenceId?: string) {
  const { data, error, isLoading, mutate } = useSWR<EvidenceTag[]>(
    caseId ? `case:${caseId}:tags${evidenceId ? `:${evidenceId}` : ""}` : null,
    caseId ? () => getEvidenceTags(caseId, evidenceId) : null,
    { revalidateOnFocus: false }
  );

  return {
    tags: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

export function useCreateEvidenceTag(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    { tag_id: string; event_id: string },
    Error,
    string,
    CreateEvidenceTagRequest
  >(
    caseId ? `case:${caseId}:tags` : `case:_disabled:tags`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return createEvidenceTag(caseId, arg);
    }
  );

  return {
    createTag: caseId ? trigger : undefined,
    isCreating: isMutating,
    error,
  };
}

export function useDeleteEvidenceTag(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    { event_id: string },
    Error,
    string,
    { tagId: string }
  >(
    caseId ? `case:${caseId}:tags:delete` : `case:_disabled:tags:delete`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return deleteEvidenceTag(caseId, arg.tagId);
    }
  );

  return {
    deleteTag: caseId ? trigger : undefined,
    isDeleting: isMutating,
    error,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// Integrity Verification
// ─────────────────────────────────────────────────────────────────────────────

export function useIntegrityVerifications(caseId: string | null, evidenceId?: string) {
  const { data, error, isLoading, mutate } = useSWR<IntegrityVerification[]>(
    caseId ? `case:${caseId}:verifications${evidenceId ? `:${evidenceId}` : ""}` : null,
    caseId ? () => getIntegrityVerifications(caseId, evidenceId) : null,
    { revalidateOnFocus: false }
  );

  return {
    verifications: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}

export function useVerifyEvidence(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    IntegrityVerification,
    Error,
    string,
    { evidenceId: string }
  >(
    caseId ? `case:${caseId}:verify` : `case:_disabled:verify`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return verifyEvidence(caseId, arg.evidenceId);
    }
  );

  return {
    verifyEvidence: caseId ? trigger : undefined,
    isVerifying: isMutating,
    error,
  };
}

export function useVerifyCaseIntegrity(caseId: string | null) {
  const { trigger, isMutating, error, data } = useSWRMutation<
    { is_valid: boolean; event_count: number; chain_head_hash: string },
    Error,
    string,
    void
  >(
    caseId ? `case:${caseId}:verify:case` : `case:_disabled:verify:case`,
    async () => {
      if (!caseId) throw new Error("No case ID");
      return verifyCaseIntegrity(caseId);
    }
  );

  return {
    verifyCaseIntegrity: caseId ? trigger : undefined,
    isVerifying: isMutating,
    verificationResult: data,
    error,
  };
}
