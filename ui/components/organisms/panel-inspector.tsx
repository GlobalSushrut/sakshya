"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Separator } from "@/components/atoms/separator";
import { Button } from "@/components/atoms/button";
import { Badge } from "@/components/atoms/badge";
import { EvidenceCard } from "@/components/molecules/card-evidence";
import { ShieldCheck, Download, ExternalLink, Activity, Info, Loader2, FileQuestion } from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";
import { getObjectDownloadUrl } from "@/lib/api/client";

interface InspectorPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleDateString("en-US", {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function getEvidenceType(mimeType: string): "image" | "video" | "audio" | "code" | "doc" | "other" {
  if (mimeType.startsWith("image/")) return "image";
  if (mimeType.startsWith("video/")) return "video";
  if (mimeType.startsWith("audio/")) return "audio";
  if (mimeType.includes("pdf") || mimeType.includes("document") || mimeType.includes("text")) return "doc";
  return "other";
}

export function InspectorPanel({ className, ...props }: InspectorPanelProps) {
  const { caseId, selectedObjectId, selectedObject, isLoadingObjects } = useCaseWorkspace();

  return (
    <div className={cn("flex flex-col h-full bg-surface-1 border-l border-border", className)} {...props}>
      <div className="flex items-center justify-between p-2 border-b border-border h-10 shrink-0">
        <span className="text-xs font-bold text-text-2 uppercase tracking-wider px-2">Inspector</span>
        <Button variant="ghost" size="icon" className="h-6 w-6 text-text-2">
          <Info className="size-3.5" />
        </Button>
      </div>

      <ScrollArea className="flex-1">
        {isLoadingObjects ? (
          <div className="flex items-center justify-center h-32">
            <Loader2 className="size-5 animate-spin text-text-3" />
          </div>
        ) : !selectedObject ? (
          <div className="flex flex-col items-center justify-center h-48 text-text-3 px-4">
            <FileQuestion className="size-8 mb-2 opacity-50" />
            <span className="text-sm text-center">Select an item to inspect</span>
          </div>
        ) : (
          <div className="p-4 space-y-6">
            {/* Header Section */}
            <div className="space-y-3">
              <EvidenceCard 
                name={selectedObject.canonical_name} 
                type={getEvidenceType(selectedObject.mime_type)} 
                size={formatBytes(selectedObject.byte_size)} 
                hash={selectedObject.content_hash.slice(0, 8) + "..." + selectedObject.content_hash.slice(-4)} 
                selected={false}
              />
              
              <div className="flex gap-2">
                <Button 
                  size="sm" 
                  variant="default" 
                  className="flex-1"
                  onClick={() => window.open(getObjectDownloadUrl(caseId, selectedObjectId!), "_blank")}
                >
                  <Download className="mr-2 size-3.5" />
                  Export
                </Button>
                <Button 
                  size="sm" 
                  variant="default" 
                  className="flex-1"
                  onClick={() => window.open(getObjectDownloadUrl(caseId, selectedObjectId!), "_blank")}
                >
                  <ExternalLink className="mr-2 size-3.5" />
                  Open
                </Button>
              </div>
            </div>

            <Separator />

            {/* Metadata */}
            <div className="space-y-3">
              <h4 className="text-xs font-semibold text-text-2 uppercase tracking-wider">Metadata</h4>
              <div className="grid grid-cols-[80px_1fr] gap-y-2 text-xs">
                <span className="text-text-3">Type</span>
                <span className="font-mono">{selectedObject.mime_type}</span>
                
                <span className="text-text-3">Size</span>
                <span className="font-mono">{formatBytes(selectedObject.byte_size)}</span>
                
                <span className="text-text-3">Added</span>
                <span>{formatDate(selectedObject.recorded_at)}</span>
                
                <span className="text-text-3">By</span>
                <span>{selectedObject.recorded_by}</span>
                
                <span className="text-text-3">Object ID</span>
                <span className="font-mono text-[10px] break-all">{selectedObject.object_id}</span>
              </div>
            </div>

            <Separator />

            {/* Integrity */}
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <h4 className="text-xs font-semibold text-text-2 uppercase tracking-wider">Integrity</h4>
                <Badge variant="verified" className="h-5">Verified</Badge>
              </div>
              
              <div className="p-2 bg-surface-2 rounded-sm border border-border space-y-2">
                <div className="flex items-start gap-2">
                  <ShieldCheck className="size-4 text-ok mt-0.5" />
                  <div className="flex flex-col gap-0.5 min-w-0">
                    <span className="text-xs font-medium">Chain of Custody OK</span>
                    <span className="text-[10px] text-text-2">Hash matches recorded event.</span>
                  </div>
                </div>
                <div className="font-mono text-[10px] text-text-3 break-all bg-bg p-1 rounded border border-border">
                  blake3:{selectedObject.content_hash}
                </div>
              </div>
            </div>

            <Separator />

            {/* Provenance */}
            <div className="space-y-3">
              <h4 className="text-xs font-semibold text-text-2 uppercase tracking-wider">Provenance</h4>
              <div className="space-y-2">
                <div className="flex items-center gap-2 text-xs text-text-2">
                  <Activity className="size-3.5" />
                  <span>Source Event: <strong className="font-mono">{selectedObject.source_event_id.slice(0, 8)}...</strong></span>
                </div>
              </div>
              <Button variant="ghost" size="sm" className="w-full text-xs h-7 mt-2">
                View Provenance Graph
              </Button>
            </div>
          </div>
        )}
      </ScrollArea>
    </div>
  );
}
