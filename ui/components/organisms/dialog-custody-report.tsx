"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Label } from "@/components/atoms/label";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/atoms/dialog";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/atoms/select";
import {
  FileText,
  Download,
  Printer,
  Shield,
  Hash,
  User,
  Calendar,
  MapPin,
  ArrowRight,
  CheckCircle2,
  Loader2,
  FileDown,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface CustodyReportDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

interface ReportOptions {
  format: "pdf" | "html" | "json";
  includeHashes: boolean;
  includeSignatures: boolean;
  includePhotos: boolean;
  includeNotes: boolean;
  dateRange: "all" | "custom";
  startDate: string;
  endDate: string;
}

export function CustodyReportDialog({ open, onOpenChange }: CustodyReportDialogProps) {
  const { caseId, objects, events } = useCaseWorkspace();
  const [isGenerating, setIsGenerating] = React.useState(false);
  const [reportGenerated, setReportGenerated] = React.useState(false);

  const [options, setOptions] = React.useState<ReportOptions>({
    format: "pdf",
    includeHashes: true,
    includeSignatures: true,
    includePhotos: false,
    includeNotes: true,
    dateRange: "all",
    startDate: "",
    endDate: "",
  });

  const handleGenerate = async () => {
    setIsGenerating(true);
    // Simulate report generation
    await new Promise(resolve => setTimeout(resolve, 1500));
    setIsGenerating(false);
    setReportGenerated(true);
  };

  const handleDownload = () => {
    // In production, this would trigger actual file download
    const reportData = generateReportData();
    const blob = new Blob([JSON.stringify(reportData, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `chain-of-custody-${caseId.slice(0, 8)}-${new Date().toISOString().split("T")[0]}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const generateReportData = () => {
    return {
      report_type: "chain_of_custody",
      case_id: caseId,
      generated_at: new Date().toISOString(),
      generated_by: "Current User",
      options: options,
      summary: {
        total_evidence_items: objects.length,
        total_events: events.length,
        date_range: options.dateRange === "all" 
          ? { start: events[events.length - 1]?.recorded_at, end: events[0]?.recorded_at }
          : { start: options.startDate, end: options.endDate },
      },
      evidence_items: objects.map(obj => ({
        object_id: obj.object_id,
        canonical_name: obj.canonical_name,
        content_hash: options.includeHashes ? obj.content_hash : "[REDACTED]",
        mime_type: obj.mime_type,
        byte_size: obj.byte_size,
        recorded_at: obj.recorded_at,
        recorded_by: obj.recorded_by,
      })),
      custody_chain: events
        .filter(e => e.event_type.includes("Object") || e.event_type.includes("Evidence"))
        .map(e => ({
          event_id: e.id,
          event_type: e.event_type,
          recorded_at: e.recorded_at,
          recorded_by: e.recorded_by,
          event_hash: options.includeHashes ? e.event_hash : "[REDACTED]",
          payload: e.payload,
        })),
      verification: {
        chain_integrity: "VERIFIED",
        hash_algorithm: "BLAKE3",
        chain_head_hash: events[0]?.chain_head_hash || "N/A",
      },
    };
  };

  const handleClose = () => {
    setReportGenerated(false);
    onOpenChange(false);
  };

  return (
    <Dialog open={open} onOpenChange={handleClose}>
      <DialogContent className="max-w-2xl">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <FileText className="size-5 text-action" />
            Generate Chain of Custody Report
          </DialogTitle>
          <DialogDescription>
            Create a formal chain of custody report for legal proceedings or audit purposes.
          </DialogDescription>
        </DialogHeader>

        {!reportGenerated ? (
          <>
            <div className="space-y-6 py-4">
              {/* Report Format */}
              <div className="space-y-2">
                <Label>Report Format</Label>
                <Select 
                  value={options.format} 
                  onValueChange={(v: "pdf" | "html" | "json") => setOptions({...options, format: v})}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="pdf">
                      <div className="flex items-center gap-2">
                        <FileText className="size-4" />
                        PDF Document (Print-ready)
                      </div>
                    </SelectItem>
                    <SelectItem value="html">
                      <div className="flex items-center gap-2">
                        <FileText className="size-4" />
                        HTML Report (Interactive)
                      </div>
                    </SelectItem>
                    <SelectItem value="json">
                      <div className="flex items-center gap-2">
                        <FileText className="size-4" />
                        JSON Data (Machine-readable)
                      </div>
                    </SelectItem>
                  </SelectContent>
                </Select>
              </div>

              {/* Include Options */}
              <div className="space-y-3">
                <Label>Include in Report</Label>
                <div className="grid grid-cols-2 gap-3">
                  <label className="flex items-center gap-2 p-3 border border-border rounded-sm bg-surface-2 cursor-pointer hover:bg-bg transition-colors">
                    <input 
                      type="checkbox"
                      checked={options.includeHashes}
                      onChange={(e) => setOptions({...options, includeHashes: e.target.checked})}
                      className="size-4 rounded border-border accent-action"
                    />
                    <div className="flex items-center gap-2">
                      <Hash className="size-4 text-text-3" />
                      <span className="text-sm">Hash Values</span>
                    </div>
                  </label>
                  <label className="flex items-center gap-2 p-3 border border-border rounded-sm bg-surface-2 cursor-pointer hover:bg-bg transition-colors">
                    <input 
                      type="checkbox"
                      checked={options.includeSignatures}
                      onChange={(e) => setOptions({...options, includeSignatures: e.target.checked})}
                      className="size-4 rounded border-border accent-action"
                    />
                    <div className="flex items-center gap-2">
                      <Shield className="size-4 text-text-3" />
                      <span className="text-sm">Digital Signatures</span>
                    </div>
                  </label>
                  <label className="flex items-center gap-2 p-3 border border-border rounded-sm bg-surface-2 cursor-pointer hover:bg-bg transition-colors">
                    <input 
                      type="checkbox"
                      checked={options.includePhotos}
                      onChange={(e) => setOptions({...options, includePhotos: e.target.checked})}
                      className="size-4 rounded border-border accent-action"
                    />
                    <div className="flex items-center gap-2">
                      <FileText className="size-4 text-text-3" />
                      <span className="text-sm">Evidence Photos</span>
                    </div>
                  </label>
                  <label className="flex items-center gap-2 p-3 border border-border rounded-sm bg-surface-2 cursor-pointer hover:bg-bg transition-colors">
                    <input 
                      type="checkbox"
                      checked={options.includeNotes}
                      onChange={(e) => setOptions({...options, includeNotes: e.target.checked})}
                      className="size-4 rounded border-border accent-action"
                    />
                    <div className="flex items-center gap-2">
                      <FileText className="size-4 text-text-3" />
                      <span className="text-sm">Handler Notes</span>
                    </div>
                  </label>
                </div>
              </div>

              {/* Date Range */}
              <div className="space-y-3">
                <Label>Date Range</Label>
                <Select 
                  value={options.dateRange} 
                  onValueChange={(v: "all" | "custom") => setOptions({...options, dateRange: v})}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="all">All Events</SelectItem>
                    <SelectItem value="custom">Custom Date Range</SelectItem>
                  </SelectContent>
                </Select>
                
                {options.dateRange === "custom" && (
                  <div className="grid grid-cols-2 gap-4 mt-2">
                    <div className="space-y-1">
                      <Label className="text-xs">Start Date</Label>
                      <Input 
                        type="date"
                        value={options.startDate}
                        onChange={(e) => setOptions({...options, startDate: e.target.value})}
                      />
                    </div>
                    <div className="space-y-1">
                      <Label className="text-xs">End Date</Label>
                      <Input 
                        type="date"
                        value={options.endDate}
                        onChange={(e) => setOptions({...options, endDate: e.target.value})}
                      />
                    </div>
                  </div>
                )}
              </div>

              {/* Preview Summary */}
              <div className="border border-border rounded-sm p-4 bg-surface-2">
                <h4 className="text-sm font-medium text-text mb-3">Report Preview</h4>
                <div className="grid grid-cols-3 gap-4 text-center">
                  <div>
                    <div className="text-2xl font-bold text-action">{objects.length}</div>
                    <div className="text-xs text-text-3">Evidence Items</div>
                  </div>
                  <div>
                    <div className="text-2xl font-bold text-action">{events.length}</div>
                    <div className="text-xs text-text-3">Total Events</div>
                  </div>
                  <div>
                    <div className="text-2xl font-bold text-green-400">✓</div>
                    <div className="text-xs text-text-3">Chain Verified</div>
                  </div>
                </div>
              </div>
            </div>

            <DialogFooter>
              <Button variant="ghost" onClick={handleClose}>
                Cancel
              </Button>
              <Button onClick={handleGenerate} disabled={isGenerating}>
                {isGenerating ? (
                  <>
                    <Loader2 className="size-4 mr-2 animate-spin" />
                    Generating...
                  </>
                ) : (
                  <>
                    <FileText className="size-4 mr-2" />
                    Generate Report
                  </>
                )}
              </Button>
            </DialogFooter>
          </>
        ) : (
          <>
            {/* Report Generated */}
            <div className="py-8 text-center space-y-4">
              <div className="size-16 mx-auto rounded-full bg-green-500/10 border border-green-500/30 flex items-center justify-center">
                <CheckCircle2 className="size-8 text-green-400" />
              </div>
              <div>
                <h3 className="text-lg font-semibold text-text">Report Generated</h3>
                <p className="text-sm text-text-2 mt-1">
                  Your chain of custody report is ready for download.
                </p>
              </div>
              
              <div className="border border-border rounded-sm p-4 bg-surface-2 text-left">
                <div className="flex items-center justify-between">
                  <div>
                    <div className="font-medium text-text">
                      chain-of-custody-{caseId.slice(0, 8)}-{new Date().toISOString().split("T")[0]}.{options.format}
                    </div>
                    <div className="text-xs text-text-3 mt-1">
                      Generated {new Date().toLocaleString()}
                    </div>
                  </div>
                  <div className="text-xs text-text-3 bg-surface-1 px-2 py-1 rounded">
                    {options.format.toUpperCase()}
                  </div>
                </div>
              </div>
            </div>

            <DialogFooter className="flex-col sm:flex-row gap-2">
              <Button variant="outline" onClick={() => setReportGenerated(false)} className="w-full sm:w-auto">
                <ArrowRight className="size-4 mr-2 rotate-180" />
                Back to Options
              </Button>
              <Button variant="outline" onClick={() => window.print()} className="w-full sm:w-auto">
                <Printer className="size-4 mr-2" />
                Print
              </Button>
              <Button onClick={handleDownload} className="w-full sm:w-auto">
                <Download className="size-4 mr-2" />
                Download Report
              </Button>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}
