/**
 * SWR hooks for Events (Timeline)
 */

import useSWR from "swr";
import { getCaseEvents } from "@/lib/api/client";
import type { Event } from "@/lib/api/types";

/**
 * Fetch events for a case (timeline)
 */
export function useCaseEvents(caseId: string | null) {
  const { data, error, isLoading, mutate } = useSWR<Event[]>(
    caseId ? `case:${caseId}:events` : null,
    caseId ? () => getCaseEvents(caseId) : null,
    {
      revalidateOnFocus: false,
    }
  );

  return {
    events: data ?? [],
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}
