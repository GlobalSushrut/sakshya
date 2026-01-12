/**
 * SWR hooks for System status
 */

import useSWR from "swr";
import { getSystemStatus } from "@/lib/api/client";
import type { SystemStatus } from "@/lib/api/types";

/**
 * Fetch system status (device, db hash, integrity, sync, version)
 */
export function useSystemStatus() {
  const { data, error, isLoading, mutate } = useSWR<SystemStatus>(
    "system:status",
    getSystemStatus,
    {
      revalidateOnFocus: false,
      refreshInterval: 30000, // Poll every 30s
    }
  );

  return {
    status: data,
    isLoading,
    isError: !!error,
    error,
    mutate,
  };
}
