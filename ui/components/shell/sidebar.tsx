"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { Button } from "@/components/atoms/button";
import { ScrollArea } from "@/components/atoms/scroll-area";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/atoms/dropdown-menu";
import {
  Briefcase,
  ChevronDown,
  Clock,
  Database,
  Layers,
  LayoutDashboard,
  Settings,
  Share,
  Loader2,
} from "lucide-react";
import { useParams, usePathname, useRouter } from "next/navigation";
import { useCases, useCase } from "@/lib/hooks/use-cases";

interface SidebarProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function Sidebar({ className, ...props }: SidebarProps) {
  const params = useParams();
  const pathname = usePathname();
  const router = useRouter();
  const caseId = params?.id as string | undefined;

  // Fetch cases for switcher and current case details
  const { cases, isLoading: isLoadingCases } = useCases();
  const { case: currentCase, isLoading: isLoadingCase } = useCase(caseId ?? null);

  const isCaseContext = !!caseId;
  const recentCases = cases.slice(0, 5);

  return (
    <div
      className={cn(
        "flex h-full w-[240px] flex-col border-r border-border bg-surface-1 text-text",
        className
      )}
      {...props}
    >
      {/* Case Switcher */}
      <div className="p-4 border-b border-border">
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              variant="default"
              className="w-full justify-between px-3 py-6 h-auto"
            >
              <div className="flex flex-col items-start gap-1 overflow-hidden">
                <span className="text-xs text-text-2 uppercase tracking-wider font-semibold">
                  {isCaseContext ? "Current Case" : "Dashboard"}
                </span>
                <div className="flex items-center gap-2 max-w-full">
                  {isCaseContext ? (
                    isLoadingCase ? (
                      <Loader2 className="size-4 animate-spin text-text-3" />
                    ) : (
                      <>
                        <Briefcase className="size-4 shrink-0 text-action" />
                        <span className="truncate font-medium">{currentCase?.title || `Case #${caseId}`}</span>
                      </>
                    )
                  ) : (
                    <>
                      <LayoutDashboard className="size-4 shrink-0 text-text-2" />
                      <span className="truncate font-medium">Overview</span>
                    </>
                  )}
                </div>
              </div>
              <ChevronDown className="size-4 shrink-0 opacity-50" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent className="w-[220px]" align="start">
            <DropdownMenuLabel>Switch Context</DropdownMenuLabel>
            <DropdownMenuSeparator />
            {isLoadingCases ? (
              <div className="flex items-center justify-center py-2">
                <Loader2 className="size-4 animate-spin text-text-3" />
              </div>
            ) : recentCases.length === 0 ? (
              <div className="px-2 py-1.5 text-sm text-text-3">No cases yet</div>
            ) : (
              recentCases.map((c) => (
                <DropdownMenuItem key={c.case_id} onClick={() => router.push(`/cases/${c.case_id}`)}>
                  <Briefcase className="mr-2 size-4" />
                  <span className="truncate">{c.title}</span>
                </DropdownMenuItem>
              ))
            )}
            <DropdownMenuSeparator />
            <DropdownMenuItem onClick={() => router.push("/")}>
              <LayoutDashboard className="mr-2 size-4" />
              <span>Back to Dashboard</span>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>

      {/* Navigation */}
      <div className="flex-1 flex flex-col min-h-0">
        {isCaseContext ? (
          <>
            {/* Case Navigation */}
            <ScrollArea className="flex-1">
              <div className="p-2 space-y-1">
                <Button 
                  variant={pathname?.endsWith("/timeline") || pathname === `/cases/${caseId}` ? "default" : "ghost"} 
                  className="w-full justify-start font-normal"
                >
                  <Clock className="mr-2 size-4" />
                  Timeline
                </Button>
                <Button variant="ghost" className="w-full justify-start font-normal">
                  <Database className="mr-2 size-4" />
                  Decisions
                </Button>
                <Button variant="ghost" className="w-full justify-start font-normal">
                  <Layers className="mr-2 size-4" />
                  Versions
                </Button>
                <Button variant="ghost" className="w-full justify-start font-normal">
                  <Share className="mr-2 size-4" />
                  Exports
                </Button>
              </div>
            </ScrollArea>
          </>
        ) : (
          /* Dashboard Navigation */
          <ScrollArea className="flex-1 px-4">
            <div className="space-y-1 py-2">
              <Button variant="ghost" className="w-full justify-start font-normal" onClick={() => router.push("/")}>
                <LayoutDashboard className="mr-2 size-4" />
                Dashboard
              </Button>
              <Button variant="ghost" className="w-full justify-start font-normal" onClick={() => router.push("/cases")}>
                <Briefcase className="mr-2 size-4" />
                All Cases
              </Button>
              <Button variant="ghost" className="w-full justify-start font-normal" onClick={() => router.push("/settings")}>
                <Settings className="mr-2 size-4" />
                Settings
              </Button>
            </div>
          </ScrollArea>
        )}
        
        {/* System Footer (Settings link always visible) */}
        <div className="p-4 border-t border-border mt-auto">
          <Button variant="ghost" className="w-full justify-start font-normal" onClick={() => router.push("/settings")}>
            <Settings className="mr-2 size-4" />
            System Settings
          </Button>
        </div>
      </div>
    </div>
  );
}
