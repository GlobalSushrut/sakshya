"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { VersionRow } from "@/components/molecules/card-version-row";
import { Plus, Filter, GitBranch } from "lucide-react";
import { FinalizeVersionDialog } from "@/components/organisms/dialog-finalize-version";

interface VersionsPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function VersionsPanel({ className, ...props }: VersionsPanelProps) {
  const [isFinalizeOpen, setIsFinalizeOpen] = React.useState(false);

  return (
    <div className={cn("flex flex-col h-full bg-surface-2", className)} {...props}>
      {/* Toolbar */}
      <div className="flex items-center justify-between p-2 border-b border-border bg-surface-1 h-10 shrink-0">
        <div className="flex items-center gap-2">
          <div className="relative">
            <Filter className="absolute left-2 top-1/2 -translate-y-1/2 size-3.5 text-text-3" />
            <Input 
              placeholder="Filter versions..." 
              className="h-7 w-[200px] pl-8 text-xs bg-surface-2"
            />
          </div>
        </div>

        <Button size="sm" className="h-7 text-xs" onClick={() => setIsFinalizeOpen(true)}>
          <Plus className="mr-1.5 size-3.5" />
          Finalize Version
        </Button>
      </div>

      {/* Content */}
      <ScrollArea className="flex-1">
        <div className="flex flex-col">
          <div className="p-4 pb-2">
            <div className="flex items-center gap-2 text-xs font-semibold text-text-2 uppercase tracking-wider mb-2">
              <GitBranch className="size-3.5" />
              <span>History</span>
            </div>
          </div>
          
          <VersionRow 
            versionId="v0.3.0"
            message="Evidence review complete. Added witness statements."
            author="Officer K"
            timestamp="Just now"
            hash="8f7a...9c21"
            tags={["Review", "Milestone"]}
            isSigned={true}
          />
          <VersionRow 
            versionId="v0.2.1"
            message="Imported CCTV footage from North Gate."
            author="Officer K"
            timestamp="2 hours ago"
            hash="a1b2...c3d4"
            isSigned={true}
          />
          <VersionRow 
            versionId="v0.2.0"
            message="Initial case setup and team assignment."
            author="System"
            timestamp="Yesterday"
            hash="e5f6...g7h8"
            tags={["Genesis"]}
            isSigned={true}
          />
        </div>
      </ScrollArea>
      
      <FinalizeVersionDialog isOpen={isFinalizeOpen} onClose={() => setIsFinalizeOpen(false)} />
    </div>
  );
}
