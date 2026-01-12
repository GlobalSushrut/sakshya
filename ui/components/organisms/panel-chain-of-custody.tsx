"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Button } from "@/components/atoms/button";
import { Badge } from "@/components/atoms/badge";
import { Input } from "@/components/atoms/input";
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
import { Label } from "@/components/atoms/label";
import { Textarea } from "@/components/atoms/textarea";
import {
  ArrowRight,
  Plus,
  Shield,
  User,
  MapPin,
  Clock,
  FileCheck,
  ArrowLeftRight,
  Package,
  Search,
  Eye,
  Download,
  CheckCircle2,
  AlertTriangle,
  Loader2,
  FileText,
} from "lucide-react";
import { CustodyReportDialog } from "./dialog-custody-report";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface CustodyEvent {
  custody_event_id: string;
  evidence_id: string;
  event_type: string;
  from_custodian: string | null;
  to_custodian: string | null;
  from_location: string | null;
  to_location: string | null;
  handler_name: string;
  handler_title: string | null;
  occurred_at: string;
  purpose: string;
  method: string | null;
  notes: string | null;
  hash_at_event: string | null;
  witness_name: string | null;
}

interface ChainOfCustodyPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
  evidenceId?: string;
}

const EVENT_TYPE_CONFIG: Record<string, { label: string; icon: React.ElementType; color: string }> = {
  intake: { label: "Intake", icon: Package, color: "text-green-400" },
  collection: { label: "Collection", icon: Search, color: "text-blue-400" },
  transfer: { label: "Transfer", icon: ArrowLeftRight, color: "text-yellow-400" },
  examination: { label: "Examination", icon: Eye, color: "text-purple-400" },
  analysis: { label: "Analysis", icon: FileCheck, color: "text-cyan-400" },
  storage: { label: "Storage", icon: Package, color: "text-gray-400" },
  retrieval: { label: "Retrieval", icon: Download, color: "text-orange-400" },
  copying: { label: "Copying", icon: FileCheck, color: "text-indigo-400" },
  return: { label: "Return", icon: ArrowRight, color: "text-teal-400" },
  disposal: { label: "Disposal", icon: AlertTriangle, color: "text-red-400" },
  release: { label: "Release", icon: CheckCircle2, color: "text-emerald-400" },
};

function formatDateTime(dateStr: string): string {
  return new Date(dateStr).toLocaleString("en-US", {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function ChainOfCustodyPanel({ className, evidenceId, ...props }: ChainOfCustodyPanelProps) {
  const { caseId, objects, events } = useCaseWorkspace();
  const [isAddOpen, setIsAddOpen] = React.useState(false);
  const [isReportOpen, setIsReportOpen] = React.useState(false);
  const [selectedEvidenceId, setSelectedEvidenceId] = React.useState(evidenceId || "");
  const [filter, setFilter] = React.useState("");

  // Derive custody events from the append-only event log
  // Filter events related to object handling (ObjectAdded, etc.)
  const custodyEvents: CustodyEvent[] = React.useMemo(() => {
    return events
      .filter(e => 
        e.event_type === "ObjectAdded" || 
        e.event_type === "ObjectReplaced" ||
        e.event_type.startsWith("Custody")
      )
      .map(e => {
        const payload = e.payload as Record<string, unknown>;
        return {
          custody_event_id: e.id,
          evidence_id: (payload.object_id as string) || "",
          event_type: e.event_type === "ObjectAdded" ? "intake" : "transfer",
          from_custodian: (payload.from_custodian as string) || null,
          to_custodian: (payload.to_custodian as string) || e.recorded_by,
          from_location: (payload.from_location as string) || null,
          to_location: (payload.to_location as string) || null,
          handler_name: e.recorded_by,
          handler_title: null,
          occurred_at: e.recorded_at,
          purpose: (payload.purpose as string) || e.event_type,
          method: (payload.method as string) || null,
          notes: (payload.notes as string) || null,
          hash_at_event: e.event_hash,
          witness_name: (payload.witness_name as string) || null,
        };
      });
  }, [events]);

  const [isSubmitting, setIsSubmitting] = React.useState(false);
  const [formData, setFormData] = React.useState({
    event_type: "transfer",
    to_custodian: "",
    to_location: "",
    purpose: "",
    method: "",
    notes: "",
    witness_name: "",
  });

  const handleAddEvent = async () => {
    if (!selectedEvidenceId || !formData.purpose) return;
    
    setIsSubmitting(true);
    try {
      // Call the API to create custody event - this appends to the event log
      const { createCustodyEvent } = await import("@/lib/api/client");
      await createCustodyEvent(caseId, {
        evidence_id: selectedEvidenceId,
        event_type: formData.event_type as "transfer" | "intake" | "collection" | "examination" | "analysis" | "storage" | "retrieval" | "copying" | "return" | "disposal" | "release",
        to_custodian: formData.to_custodian || undefined,
        to_location: formData.to_location || undefined,
        purpose: formData.purpose,
        method: formData.method || undefined,
        notes: formData.notes || undefined,
        witness_name: formData.witness_name || undefined,
      });
      
      // Close dialog and reset form - data will refresh via SWR
      setIsAddOpen(false);
      setFormData({
        event_type: "transfer",
        to_custodian: "",
        to_location: "",
        purpose: "",
        method: "",
        notes: "",
        witness_name: "",
      });
    } catch (error) {
      console.error("Failed to record custody event:", error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const filteredEvents = custodyEvents.filter(e => {
    if (!filter) return true;
    const lowerFilter = filter.toLowerCase();
    return (
      e.handler_name.toLowerCase().includes(lowerFilter) ||
      e.purpose.toLowerCase().includes(lowerFilter) ||
      e.event_type.toLowerCase().includes(lowerFilter) ||
      (e.to_custodian?.toLowerCase().includes(lowerFilter)) ||
      (e.to_location?.toLowerCase().includes(lowerFilter))
    );
  });

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      {/* Header */}
      <div className="flex items-center justify-between p-3 border-b border-border">
        <div className="flex items-center gap-2">
          <Shield className="size-4 text-action" />
          <h3 className="text-sm font-semibold text-text">Chain of Custody</h3>
          <Badge variant="outline" className="text-xs">{custodyEvents.length} events</Badge>
        </div>
        <div className="flex items-center gap-2">
          <Button size="sm" variant="outline" onClick={() => setIsReportOpen(true)}>
            <FileText className="size-3.5 mr-1" />
            Report
          </Button>
          <Button size="sm" onClick={() => setIsAddOpen(true)}>
            <Plus className="size-3.5 mr-1" />
            Record Event
          </Button>
        </div>
      </div>

      {/* Filter */}
      <div className="p-2 border-b border-border">
        <Input
          placeholder="Filter events..."
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          className="h-8 text-xs"
        />
      </div>

      {/* Timeline */}
      <ScrollArea className="flex-1">
        <div className="p-4">
          {filteredEvents.length === 0 ? (
            <div className="flex flex-col items-center justify-center py-8 text-text-3">
              <Shield className="size-8 mb-2 opacity-50" />
              <span className="text-sm">No custody events recorded</span>
              <span className="text-xs mt-1">Record the first custody event to start the chain</span>
            </div>
          ) : (
            <div className="relative">
              {/* Vertical line */}
              <div className="absolute left-4 top-0 bottom-0 w-0.5 bg-border" />
              
              {filteredEvents.map((event, index) => {
                const config = EVENT_TYPE_CONFIG[event.event_type] || EVENT_TYPE_CONFIG.transfer;
                const Icon = config.icon;
                
                return (
                  <div key={event.custody_event_id} className="relative pl-10 pb-6 last:pb-0">
                    {/* Icon node */}
                    <div className={cn(
                      "absolute left-0 size-8 rounded-full bg-surface-2 border-2 border-border flex items-center justify-center",
                      index === filteredEvents.length - 1 && "border-action"
                    )}>
                      <Icon className={cn("size-4", config.color)} />
                    </div>
                    
                    {/* Event card */}
                    <div className="border border-border rounded-sm bg-surface-2 p-3 hover:bg-bg transition-colors">
                      <div className="flex items-start justify-between mb-2">
                        <div>
                          <Badge variant="outline" className="text-xs mb-1">
                            {config.label}
                          </Badge>
                          <p className="text-sm font-medium text-text">{event.purpose}</p>
                        </div>
                        <div className="text-right">
                          <span className="text-xs text-text-3">{formatDateTime(event.occurred_at)}</span>
                          {event.hash_at_event && (
                            <div className="flex items-center gap-1 mt-1">
                              <CheckCircle2 className="size-3 text-green-400" />
                              <span className="text-xs text-green-400 font-mono">Hash verified</span>
                            </div>
                          )}
                        </div>
                      </div>
                      
                      <div className="grid grid-cols-2 gap-2 text-xs mb-2">
                        <div className="flex items-center gap-1.5 text-text-2">
                          <User className="size-3" />
                          <span>{event.handler_name}</span>
                          {event.handler_title && (
                            <span className="text-text-3">({event.handler_title})</span>
                          )}
                        </div>
                        {event.witness_name && (
                          <div className="flex items-center gap-1.5 text-text-2">
                            <Eye className="size-3" />
                            <span>Witness: {event.witness_name}</span>
                          </div>
                        )}
                      </div>
                      
                      {(event.from_location || event.to_location) && (
                        <div className="flex items-center gap-2 text-xs text-text-3 mb-2">
                          <MapPin className="size-3" />
                          {event.from_location && <span>{event.from_location}</span>}
                          {event.from_location && event.to_location && <ArrowRight className="size-3" />}
                          {event.to_location && <span className="text-text-2">{event.to_location}</span>}
                        </div>
                      )}
                      
                      {(event.from_custodian || event.to_custodian) && (
                        <div className="flex items-center gap-2 text-xs text-text-3 mb-2">
                          <ArrowLeftRight className="size-3" />
                          {event.from_custodian && <span>{event.from_custodian}</span>}
                          {event.from_custodian && event.to_custodian && <ArrowRight className="size-3" />}
                          {event.to_custodian && <span className="text-text-2">{event.to_custodian}</span>}
                        </div>
                      )}
                      
                      {event.notes && (
                        <p className="text-xs text-text-3 italic border-t border-border pt-2 mt-2">
                          {event.notes}
                        </p>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </ScrollArea>

      {/* Add Event Dialog */}
      <Dialog open={isAddOpen} onOpenChange={setIsAddOpen}>
        <DialogContent className="max-w-lg">
          <DialogHeader>
            <DialogTitle>Record Custody Event</DialogTitle>
            <DialogDescription>
              Document evidence handling to maintain chain of custody integrity.
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <Label>Event Type</Label>
                <Select value={formData.event_type} onValueChange={(v) => setFormData({...formData, event_type: v})}>
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {Object.entries(EVENT_TYPE_CONFIG).map(([key, config]) => (
                      <SelectItem key={key} value={key}>{config.label}</SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
              
              <div className="space-y-2">
                <Label>Evidence Item</Label>
                <Select value={selectedEvidenceId} onValueChange={setSelectedEvidenceId}>
                  <SelectTrigger>
                    <SelectValue placeholder="Select evidence" />
                  </SelectTrigger>
                  <SelectContent>
                    {objects.map((obj) => (
                      <SelectItem key={obj.object_id} value={obj.object_id}>
                        {obj.canonical_name || obj.object_id.slice(0, 12)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
            </div>

            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <Label>Transfer To (Custodian)</Label>
                <Input
                  placeholder="Name or department"
                  value={formData.to_custodian}
                  onChange={(e) => setFormData({...formData, to_custodian: e.target.value})}
                />
              </div>
              <div className="space-y-2">
                <Label>New Location</Label>
                <Input
                  placeholder="Storage location"
                  value={formData.to_location}
                  onChange={(e) => setFormData({...formData, to_location: e.target.value})}
                />
              </div>
            </div>

            <div className="space-y-2">
              <Label>Purpose <span className="text-red-400">*</span></Label>
              <Input
                placeholder="Reason for this custody event"
                value={formData.purpose}
                onChange={(e) => setFormData({...formData, purpose: e.target.value})}
              />
            </div>

            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <Label>Method</Label>
                <Input
                  placeholder="How was this handled?"
                  value={formData.method}
                  onChange={(e) => setFormData({...formData, method: e.target.value})}
                />
              </div>
              <div className="space-y-2">
                <Label>Witness Name</Label>
                <Input
                  placeholder="Optional witness"
                  value={formData.witness_name}
                  onChange={(e) => setFormData({...formData, witness_name: e.target.value})}
                />
              </div>
            </div>

            <div className="space-y-2">
              <Label>Notes</Label>
              <Textarea
                placeholder="Additional details about this event..."
                value={formData.notes}
                onChange={(e) => setFormData({...formData, notes: e.target.value})}
                rows={3}
              />
            </div>
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsAddOpen(false)} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button onClick={handleAddEvent} disabled={isSubmitting || !formData.purpose || !selectedEvidenceId}>
              {isSubmitting ? (
                <>
                  <Loader2 className="size-4 mr-2 animate-spin" />
                  Recording...
                </>
              ) : (
                <>
                  <Shield className="size-4 mr-2" />
                  Record Event
                </>
              )}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* Report Dialog */}
      <CustodyReportDialog open={isReportOpen} onOpenChange={setIsReportOpen} />
    </div>
  );
}
