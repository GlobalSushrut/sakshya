/**
 * SWR hooks for Records (Notes, Milestones, Communications)
 */

import useSWRMutation from "swr/mutation";
import { addNote, addMilestone, addCommunication } from "@/lib/api/client";
import type {
  AddNoteRequest,
  AddMilestoneRequest,
  AddCommunicationRequest,
  AddRecordResult,
} from "@/lib/api/types";

/**
 * Add note mutation
 */
export function useAddNote(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    AddRecordResult,
    Error,
    string,
    AddNoteRequest
  >(
    caseId ? `case:${caseId}:events` : `case:_disabled:events`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return addNote(caseId, arg);
    }
  );

  return {
    addNote: caseId ? trigger : undefined,
    isAdding: isMutating,
    error,
  };
}

/**
 * Add milestone mutation
 */
export function useAddMilestone(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    AddRecordResult,
    Error,
    string,
    AddMilestoneRequest
  >(
    caseId ? `case:${caseId}:events` : `case:_disabled:events`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return addMilestone(caseId, arg);
    }
  );

  return {
    addMilestone: caseId ? trigger : undefined,
    isAdding: isMutating,
    error,
  };
}

/**
 * Add communication mutation
 */
export function useAddCommunication(caseId: string | null) {
  const { trigger, isMutating, error } = useSWRMutation<
    AddRecordResult,
    Error,
    string,
    AddCommunicationRequest
  >(
    caseId ? `case:${caseId}:events` : `case:_disabled:events`,
    async (_key, { arg }) => {
      if (!caseId) throw new Error("No case ID");
      return addCommunication(caseId, arg);
    }
  );

  return {
    addCommunication: caseId ? trigger : undefined,
    isAdding: isMutating,
    error,
  };
}
