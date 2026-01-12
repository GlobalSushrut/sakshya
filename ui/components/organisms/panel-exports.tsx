"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { ExportRow } from "@/components/molecules/card-export-row";
import { Plus, Filter, Share } from "lucide-react";
import { ExportPackDialog } from "@/components/organisms/dialog-export-pack";

interface ExportsPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function ExportsPanel({ className, ...props }: ExportsPanelProps) {
  const [isExportOpen, setIsExportOpen] = React.useState(false);

  return (
    <div className={cn("flex flex-col h-full bg-surface-2", className)} {...props}>
      {/* Toolbar */}
      <div className="flex items-center justify-between p-2 border-b border-border bg-surface-1 h-10 shrink-0">
        <div className="flex items-center gap-2">
          <div className="relative">
            <Filter className="absolute left-2 top-1/2 -translate-y-1/2 size-3.5 text-text-3" />
            <Input 
              placeholder="Filter exports..." 
              className="h-7 w-[200px] pl-8 text-xs bg-surface-2"
            />
          </div>
        </div>

        <Button size="sm" className="h-7 text-xs" onClick={() => setIsExportOpen(true)}>
          <Plus className="mr-1.5 size-3.5" />
          New Export
        </Button>
      </div>

      {/* Content */}
      <ScrollArea className="flex-1">
        <div className="flex flex-col">
          <div className="p-4 pb-2">
            <div className="flex items-center gap-2 text-xs font-semibold text-text-2 uppercase tracking-wider mb-2">
              <Share className="size-3.5" />
              <span>Generated Packs</span>
            </div>
          </div>
          
          <ExportRow 
            profile="Full Audit Pack"
            generatedAt="Jan 10, 14:00"
            sealHash="sha256:a1b2..."
            verified={true}
          />
          <ExportRow 
            profile="Disclosure Report (PDF)"
            generatedAt="Jan 09, 17:30"
            sealHash="sha256:e5f6..."
            verified={true}
          />
        </div>
      </ScrollArea>
      
      <ExportPackDialog isOpen={isExportOpen} onClose={() => setIsExportOpen(false)} />
    </div>
  );
}
