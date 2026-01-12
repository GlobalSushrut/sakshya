"use client"

import * as React from "react";
import { cn } from "@/lib/utils";
import { Button } from "@/components/atoms/button";
import { 
  ZoomIn, 
  ZoomOut, 
  RotateCw, 
  Type, 
  Image as ImageIcon, 
  Eye, 
  Pencil, 
  Eraser,
  Download,
  Expand,
  Shield,
  Tag,
  CheckCircle,
} from "lucide-react";
import { CustodyTransferDialog } from "@/components/organisms/dialog-custody-transfer";
import { IntegrityIndicator } from "@/components/molecules/badge-integrity";
import { Lightbox } from "@/components/organisms/lightbox";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";
import { getObjectDownloadUrl } from "@/lib/api/client";

interface EvidenceViewerPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function EvidenceViewerPanel({ className, ...props }: EvidenceViewerPanelProps) {
  const [viewMode, setViewMode] = React.useState<"source" | "text">("source");
  const [isLightboxOpen, setIsLightboxOpen] = React.useState(false);
  const [isCustodyDialogOpen, setIsCustodyDialogOpen] = React.useState(false);

  const { caseId, selectedObject } = useCaseWorkspace();

  const downloadUrl = React.useMemo(() => {
    if (!selectedObject) return null;
    return getObjectDownloadUrl(caseId, selectedObject.object_id);
  }, [caseId, selectedObject]);

  const isImage = !!selectedObject?.mime_type?.startsWith("image/");
  const isPdf = selectedObject?.mime_type === "application/pdf" || selectedObject?.mime_type?.includes("pdf");

  return (
    <div className={cn("flex flex-col h-full bg-surface-2", className)} {...props}>
      {/* Viewer Toolbar */}
      <div className="flex items-center justify-between p-2 border-b border-border bg-surface-1 h-10 shrink-0">
        <div className="flex items-center gap-1">
          <Button 
            variant={viewMode === "source" ? "default" : "ghost"} 
            size="sm" 
            className="h-7 text-xs"
            onClick={() => setViewMode("source")}
          >
            <ImageIcon className="mr-1.5 size-3.5" />
            Source
          </Button>
          <Button 
            variant={viewMode === "text" ? "default" : "ghost"} 
            size="sm" 
            className="h-7 text-xs"
            onClick={() => setViewMode("text")}
          >
            <Type className="mr-1.5 size-3.5" />
            Text
          </Button>
        </div>

        <div className="flex items-center gap-1">
          <div className="h-4 w-[1px] bg-border mx-1" />
          <Button variant="ghost" size="icon" className="h-7 w-7">
            <ZoomOut className="size-3.5" />
          </Button>
          <span className="text-xs font-mono w-12 text-center">100%</span>
          <Button variant="ghost" size="icon" className="h-7 w-7">
            <ZoomIn className="size-3.5" />
          </Button>
          <Button variant="ghost" size="icon" className="h-7 w-7">
            <RotateCw className="size-3.5" />
          </Button>
          <Button variant="ghost" size="icon" className="h-7 w-7" onClick={() => setIsLightboxOpen(true)} title="Full Screen">
             <Expand className="size-3.5" />
          </Button>
          <div className="h-4 w-[1px] bg-border mx-1" />
          <Button variant="ghost" size="icon" className="h-7 w-7" title="Annotate">
            <Pencil className="size-3.5" />
          </Button>
          <Button variant="ghost" size="icon" className="h-7 w-7 text-error hover:text-error hover:bg-error/10" title="Redact">
            <Eraser className="size-3.5" />
          </Button>
          <div className="h-4 w-[1px] bg-border mx-1" />
          <Button 
            variant="ghost" 
            size="icon" 
            className="h-7 w-7" 
            title="Record Custody Event"
            onClick={() => setIsCustodyDialogOpen(true)}
            disabled={!selectedObject}
          >
            <Shield className="size-3.5" />
          </Button>
          {selectedObject && <IntegrityIndicator status="verified" />}
        </div>

        <Button
          variant="ghost"
          size="sm"
          className="h-7 text-xs"
          onClick={() => downloadUrl && window.open(downloadUrl, "_blank")}
          disabled={!downloadUrl}
        >
          <Download className="mr-1.5 size-3.5" />
          Download
        </Button>
      </div>

      {/* Viewer Canvas */}
      <div className="flex-1 relative overflow-hidden bg-surface-2 flex items-center justify-center p-4">
        {!selectedObject ? (
          <div className="text-xs text-text-3">Select an evidence file from the left tree to preview.</div>
        ) : viewMode === "source" ? (
          <div className="relative w-full h-full border border-border bg-bg overflow-hidden">
            {isImage && downloadUrl ? (
              <div className="w-full h-full flex items-center justify-center">
                <img
                  src={downloadUrl}
                  alt={selectedObject.canonical_name}
                  className="max-w-full max-h-full object-contain cursor-zoom-in"
                  onClick={() => setIsLightboxOpen(true)}
                />
              </div>
            ) : isPdf && downloadUrl ? (
              <iframe
                title={selectedObject.canonical_name}
                src={downloadUrl}
                className="w-full h-full"
              />
            ) : (
              <div className="w-full h-full flex flex-col items-center justify-center text-text-3 gap-2">
                <ImageIcon className="size-10 opacity-30" />
                <div className="text-sm">Preview not available for this file type.</div>
                <Button variant="outline" size="sm" onClick={() => downloadUrl && window.open(downloadUrl, "_blank")}
                  disabled={!downloadUrl}
                >
                  <Download className="mr-2 size-4" />
                  Download
                </Button>
              </div>
            )}
          </div>
        ) : (
          <div className="w-full h-full border border-border bg-bg flex items-center justify-center p-4">
            <div className="text-xs text-text-3">
              Text extraction/OCR is not implemented yet. Use Download for now.
            </div>
          </div>
        )}
      </div>

      <Lightbox 
        isOpen={isLightboxOpen} 
        onClose={() => setIsLightboxOpen(false)}
        src={downloadUrl || ""}
        alt={selectedObject?.canonical_name || "Evidence Preview"}
        metadata={{
          filename: selectedObject?.canonical_name || "",
          size: selectedObject ? `${Math.round(selectedObject.byte_size / 1024)} KB` : "",
          hash: selectedObject ? `${selectedObject.content_hash.slice(0, 8)}...${selectedObject.content_hash.slice(-4)}` : ""
        }}
      />

      {/* Custody Transfer Dialog */}
      <CustodyTransferDialog
        open={isCustodyDialogOpen}
        onOpenChange={setIsCustodyDialogOpen}
        evidence={selectedObject ?? null}
        currentCustodian="Current User"
        currentLocation="Evidence Repository"
        onTransfer={async (data) => {
          console.log("Custody transfer recorded:", data);
          // In production, this would call the API
        }}
      />
    </div>
  );
}
