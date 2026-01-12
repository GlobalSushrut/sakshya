"use client";

import * as React from "react";
import { Badge } from "@/components/atoms/badge";
import { Button } from "@/components/atoms/button";
import { CaseRow } from "@/components/molecules/card-case-row";
import { MainLayout } from "@/components/shell/main-layout";
import { useCases } from "@/lib/hooks/use-cases";
import { useSystemStatus } from "@/lib/hooks/use-system";
import { createCase } from "@/lib/api/client";
import { getOperatorProfile, isDemoMode, isSessionUnlocked } from "@/lib/security";
import { 
  ShieldCheck, 
  RefreshCcw, 
  Plus, 
  HardDrive,
  Loader2,
  AlertCircle,
} from "lucide-react";
import Link from "next/link";
import { useRouter } from "next/navigation";

function formatRelativeTime(dateStr: string): string {
  const date = new Date(dateStr);
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffMins < 1) return "just now";
  if (diffMins < 60) return `${diffMins}m ago`;
  if (diffHours < 24) return `${diffHours}h ago`;
  if (diffDays < 7) return `${diffDays}d ago`;
  return `${Math.floor(diffDays / 7)}w ago`;
}

export default function DashboardPage() {
  const router = useRouter();
  const { cases, isLoading: isLoadingCases, isError: isCasesError, mutate: mutateCases } = useCases();
  const { status, isLoading: isLoadingStatus } = useSystemStatus();

  const demoCaseBootstrapped = React.useRef(false);

  React.useEffect(() => {
    const op = getOperatorProfile();
    if (!op.identifier || !isSessionUnlocked()) {
      router.push("/login");
    }
  }, [router]);

  React.useEffect(() => {
    if (!isDemoMode()) return;
    const op = getOperatorProfile();
    if (!op.identifier) return;
    if (isLoadingCases || isCasesError) return;
    if (cases.length > 0) return;
    if (demoCaseBootstrapped.current) return;

    demoCaseBootstrapped.current = true;

    createCase({
      title: "Demo Case: Getting Started",
      category: "incident",
    })
      .then(() => mutateCases())
      .catch(() => {
        demoCaseBootstrapped.current = false;
      });
  }, [cases.length, isCasesError, isLoadingCases, mutateCases]);

  const recentCases = cases.slice(0, 10);

  return (
    <MainLayout>
      <div className="flex flex-col h-full bg-bg">
        {/* Dashboard Header */}
        <div className="flex items-center justify-between p-6 pb-2">
          <div className="flex flex-col gap-1">
            <h1 className="text-xl font-bold text-text">Welcome back, Officer.</h1>
            <p className="text-sm text-text-2">
              System is offline-capable. Local storage active.
            </p>
          </div>
          <Link href="/cases/new">
            <Button>
              <Plus className="mr-2 size-4" />
              New Case
            </Button>
          </Link>
        </div>

        {/* System Health Grid */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4 px-6 py-4">
          <div className="flex items-center gap-3 p-3 rounded-sm border border-border bg-surface-1">
            <div className="size-10 rounded-full bg-surface-2 flex items-center justify-center text-text-2">
              <HardDrive className="size-5" />
            </div>
            <div className="flex flex-col">
              <span className="text-xs font-semibold text-text-2 uppercase tracking-wider">Storage</span>
              <div className="flex items-center gap-2">
                {isLoadingStatus ? (
                  <Loader2 className="size-4 animate-spin text-text-3" />
                ) : (
                  <>
                    <span className="text-sm font-medium text-text">
                      {status?.sync_status === "Local" ? "Local" : "Synced"}
                    </span>
                    <Badge variant="verified" className="h-5">OK</Badge>
                  </>
                )}
              </div>
            </div>
          </div>

          <div className="flex items-center gap-3 p-3 rounded-sm border border-border bg-surface-1">
            <div className="size-10 rounded-full bg-surface-2 flex items-center justify-center text-text-2">
              <RefreshCcw className="size-5" />
            </div>
            <div className="flex flex-col">
              <span className="text-xs font-semibold text-text-2 uppercase tracking-wider">Sync</span>
              <div className="flex items-center gap-2">
                {isLoadingStatus ? (
                  <Loader2 className="size-4 animate-spin text-text-3" />
                ) : (
                  <>
                    <span className="text-sm font-medium text-text">
                      {status?.sync_status || "Offline"}
                    </span>
                    <Badge 
                      variant={status?.sync_status === "Synced" ? "verified" : "outline"} 
                      className={status?.sync_status === "Synced" ? "h-5" : "h-5 text-text-3 border-text-3"}
                    >
                      {status?.sync_status === "Synced" ? "OK" : "Pending"}
                    </Badge>
                  </>
                )}
              </div>
            </div>
          </div>

          <div className="flex items-center gap-3 p-3 rounded-sm border border-border bg-surface-1">
            <div className="size-10 rounded-full bg-surface-2 flex items-center justify-center text-text-2">
              <ShieldCheck className="size-5" />
            </div>
            <div className="flex flex-col">
              <span className="text-xs font-semibold text-text-2 uppercase tracking-wider">Integrity</span>
              <div className="flex items-center gap-2">
                {isLoadingStatus ? (
                  <Loader2 className="size-4 animate-spin text-text-3" />
                ) : (
                  <>
                    <span className="text-sm font-medium text-text">
                      {status?.integrity || "Unknown"}
                    </span>
                    <Badge 
                      variant={status?.integrity === "OK" ? "verified" : "broken"} 
                      className="h-5"
                    >
                      {status?.integrity === "OK" ? "Secure" : "Check"}
                    </Badge>
                  </>
                )}
              </div>
            </div>
          </div>
        </div>

        {/* Recent Cases */}
        <div className="flex flex-col flex-1 px-6 pb-6 min-h-0">
          <div className="flex items-center justify-between mb-2">
            <h2 className="text-sm font-semibold text-text-2 uppercase tracking-wider">Recent Cases</h2>
            <Link href="/cases">
              <Button variant="link" size="sm" className="h-auto p-0 text-action">
                View All
              </Button>
            </Link>
          </div>
          
          <div className="flex-1 border border-border rounded-sm bg-surface-1 overflow-hidden">
            {isLoadingCases ? (
              <div className="flex items-center justify-center h-32">
                <Loader2 className="size-6 animate-spin text-text-3" />
              </div>
            ) : isCasesError ? (
              <div className="flex flex-col items-center justify-center h-32 text-text-3">
                <AlertCircle className="size-6 mb-2" />
                <span className="text-sm">Failed to load cases</span>
                <span className="text-xs mt-1">Is the kernel-api running?</span>
              </div>
            ) : recentCases.length === 0 ? (
              <div className="flex flex-col items-center justify-center h-32 text-text-3">
                <span className="text-sm">No cases yet</span>
                <Link href="/cases/new" className="text-action text-sm mt-1 hover:underline">
                  Create your first case
                </Link>
              </div>
            ) : (
              <div className="flex flex-col">
                {recentCases.map((c) => (
                  <Link key={c.case_id} href={`/cases/${c.case_id}`}>
                    <CaseRow 
                      title={c.title}
                      id={c.case_id}
                      status={c.status === "Open" ? "active" : c.status === "Archived" ? "archived" : "active"}
                      owner={c.created_by}
                      lastActive={formatRelativeTime(c.created_at)}
                    />
                  </Link>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </MainLayout>
  );
}
