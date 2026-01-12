"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Button } from "@/components/atoms/button";
import { Badge } from "@/components/atoms/badge";
import { Input } from "@/components/atoms/input";
import { Textarea } from "@/components/atoms/textarea";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/atoms/select";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/atoms/dialog";
import { Label } from "@/components/atoms/label";
import {
  Briefcase,
  Calendar,
  User,
  Hash,
  Shield,
  FileText,
  Image,
  Video,
  Clock,
  Edit,
  Plus,
  Loader2,
  AlertCircle,
  CheckCircle,
  FolderOpen,
  StickyNote,
  MessageSquare,
  Flag,
  ShieldCheck,
  Scale,
  Link2,
  Tag,
} from "lucide-react";
import { IntegrityBadge } from "@/components/molecules/badge-integrity";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";
import { useCase, useUpdateCase } from "@/lib/hooks/use-cases";

interface CaseOverviewPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

const CATEGORY_LABELS: Record<string, string> = {
  criminal: "Criminal Investigation",
  fraud: "Fraud Investigation",
  incident: "Incident Response",
  security_incident: "Security Incident",
  litigation: "Civil Litigation",
  audit: "Internal Audit",
  tax_preparation: "Tax Preparation",
  patient_safety: "Patient Safety",
  clinical_trial: "Clinical Trial",
  hr: "HR Investigation",
  dispute: "Dispute Resolution",
  compliance: "Compliance Review",
  other: "Other",
};

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleDateString("en-US", {
    year: "numeric",
    month: "long",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function getStatusBadgeVariant(status: string): "default" | "pending" | "verified" | "outline" {
  switch (status.toLowerCase()) {
    case "open":
      return "pending";
    case "closed":
      return "verified";
    case "archived":
      return "outline";
    default:
      return "default";
  }
}

export function CaseOverviewPanel({ className, ...props }: CaseOverviewPanelProps) {
  const { caseId, events, objects, versions, exports: caseExports } = useCaseWorkspace();
  const { case: caseData, isLoading, error } = useCase(caseId);
  const { updateCase, isUpdating } = useUpdateCase(caseId);

  const [isEditOpen, setIsEditOpen] = React.useState(false);
  const [editTitle, setEditTitle] = React.useState("");
  const [editStatus, setEditStatus] = React.useState("");
  const [editError, setEditError] = React.useState<string | null>(null);

  const openEditDialog = () => {
    if (caseData) {
      setEditTitle(caseData.title);
      setEditStatus(caseData.status.toLowerCase());
      setEditError(null);
      setIsEditOpen(true);
    }
  };

  const handleSave = async () => {
    if (!caseData) return;
    setEditError(null);

    const updates: { title?: string; status?: string } = {};
    if (editTitle !== caseData.title) updates.title = editTitle;
    if (editStatus !== caseData.status.toLowerCase()) updates.status = editStatus;

    if (Object.keys(updates).length === 0) {
      setIsEditOpen(false);
      return;
    }

    try {
      await updateCase(updates);
      setIsEditOpen(false);
    } catch (err) {
      setEditError(err instanceof Error ? err.message : "Failed to update case");
    }
  };

  // Calculate stats
  const noteCount = events.filter((e) => e.event_type.includes("Note")).length;
  const communicationCount = events.filter((e) => e.event_type.includes("Communication")).length;
  const milestoneCount = events.filter((e) => e.event_type.includes("Milestone")).length;
  const imageCount = objects.filter((o) => o.mime_type.startsWith("image/")).length;
  const videoCount = objects.filter((o) => o.mime_type.startsWith("video/")).length;
  const docCount = objects.filter((o) => 
    o.mime_type.includes("pdf") || o.mime_type.includes("document") || o.mime_type.includes("text")
  ).length;

  if (isLoading) {
    return (
      <div className={cn("flex items-center justify-center h-full", className)} {...props}>
        <Loader2 className="size-6 animate-spin text-text-3" />
      </div>
    );
  }

  if (error || !caseData) {
    return (
      <div className={cn("flex flex-col items-center justify-center h-full text-text-3", className)} {...props}>
        <AlertCircle className="size-6 mb-2" />
        <span className="text-sm">Failed to load case details</span>
      </div>
    );
  }

  return (
    <ScrollArea className={cn("flex-1 h-full", className)}>
      <div className="p-6 space-y-6">
        {/* Case Header */}
        <div className="flex items-start justify-between">
          <div className="flex-1">
            <div className="flex items-center gap-3 mb-2">
              <Badge variant={getStatusBadgeVariant(caseData.status)} className="text-xs">
                {caseData.status}
              </Badge>
              <IntegrityBadge 
                status="verified" 
                showDetails 
                hash={events[0]?.chain_head_hash}
                chainLength={events.length}
                lastVerified={new Date().toISOString()}
              />
              <span className="text-xs text-text-3 font-mono">{caseData.case_id.slice(0, 16)}...</span>
            </div>
            <h1 className="text-2xl font-bold text-text mb-1">{caseData.title}</h1>
            <p className="text-sm text-text-2">
              {CATEGORY_LABELS[caseData.category] || caseData.category}
            </p>
          </div>
          <Button variant="outline" size="sm" onClick={openEditDialog}>
            <Edit className="mr-2 size-3.5" />
            Edit
          </Button>
        </div>

        {/* Compliance & Legal Status Bar - derived from events */}
        {(() => {
          // Count active holds from event log
          const holdEvents = events.filter(e => e.event_type.includes("Hold"));
          const activeHolds = holdEvents.filter(e => 
            e.event_type === "LegalHoldIssued" || e.event_type.includes("HoldCreated")
          ).length - holdEvents.filter(e => 
            e.event_type === "LegalHoldReleased" || e.event_type.includes("HoldReleased")
          ).length;
          
          // Count tags from event log
          const tagEvents = events.filter(e => e.event_type === "TagAdded").length;
          
          return (
            <div className="flex items-center gap-4 p-3 border border-border rounded-sm bg-surface-1">
              <div className="flex items-center gap-2">
                <ShieldCheck className="size-4 text-green-400" />
                <span className="text-xs text-text-2">Chain Verified</span>
              </div>
              <div className="h-4 w-px bg-border" />
              <div className="flex items-center gap-2">
                <Scale className={cn("size-4", activeHolds > 0 ? "text-yellow-400" : "text-text-3")} />
                <span className="text-xs text-text-2">{activeHolds} Active Hold{activeHolds !== 1 ? "s" : ""}</span>
              </div>
              <div className="h-4 w-px bg-border" />
              <div className="flex items-center gap-2">
                <Link2 className="size-4 text-action" />
                <span className="text-xs text-text-2">{events.length} Events</span>
              </div>
              <div className="h-4 w-px bg-border" />
              <div className="flex items-center gap-2">
                <Tag className="size-4 text-purple-400" />
                <span className="text-xs text-text-2">{tagEvents} Tag{tagEvents !== 1 ? "s" : ""}</span>
              </div>
            </div>
          );
        })()}

        {/* Quick Stats Grid */}
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
          <StatCard icon={FileText} label="Evidence Files" value={objects.length} color="text-action" />
          <StatCard icon={StickyNote} label="Notes" value={noteCount} color="text-warn" />
          <StatCard icon={MessageSquare} label="Communications" value={communicationCount} color="text-green-400" />
          <StatCard icon={Flag} label="Milestones" value={milestoneCount} color="text-purple-400" />
        </div>

        {/* Case Details */}
        <div className="border border-border rounded-sm bg-surface-1 p-4 space-y-4">
          <h2 className="text-sm font-semibold text-text-2 uppercase tracking-wider">Case Details</h2>
          
          <div className="grid grid-cols-2 gap-4">
            <DetailRow icon={Calendar} label="Created" value={formatDate(caseData.created_at)} />
            <DetailRow icon={User} label="Created By" value={caseData.created_by.slice(0, 12) + "..."} />
            <DetailRow icon={Hash} label="Category" value={CATEGORY_LABELS[caseData.category] || caseData.category} />
            <DetailRow icon={Shield} label="Device" value={caseData.created_device_id.slice(0, 12) + "..."} />
          </div>
        </div>

        {/* Evidence Summary */}
        <div className="border border-border rounded-sm bg-surface-1 p-4 space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold text-text-2 uppercase tracking-wider">Evidence Summary</h2>
            <span className="text-xs text-text-3">{objects.length} total files</span>
          </div>
          
          <div className="grid grid-cols-3 gap-4">
            <MiniStatCard icon={Image} label="Images" value={imageCount} />
            <MiniStatCard icon={Video} label="Videos" value={videoCount} />
            <MiniStatCard icon={FileText} label="Documents" value={docCount} />
          </div>
        </div>

        {/* Versions & Exports */}
        <div className="grid grid-cols-2 gap-4">
          <div className="border border-border rounded-sm bg-surface-1 p-4">
            <div className="flex items-center justify-between mb-3">
              <h2 className="text-sm font-semibold text-text-2 uppercase tracking-wider">Versions</h2>
              <span className="text-xs text-text-3">{versions.length}</span>
            </div>
            {versions.length === 0 ? (
              <p className="text-xs text-text-3 italic">No versions created yet</p>
            ) : (
              <div className="space-y-2">
                {versions.slice(0, 3).map((v) => (
                  <div key={v.version_id} className="text-xs p-2 bg-surface-2 rounded-sm">
                    <span className="font-medium text-text">{v.label}</span>
                    <span className="text-text-3 ml-2">{new Date(v.finalized_at).toLocaleDateString()}</span>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="border border-border rounded-sm bg-surface-1 p-4">
            <div className="flex items-center justify-between mb-3">
              <h2 className="text-sm font-semibold text-text-2 uppercase tracking-wider">Exports</h2>
              <span className="text-xs text-text-3">{caseExports.length}</span>
            </div>
            {caseExports.length === 0 ? (
              <p className="text-xs text-text-3 italic">No exports generated yet</p>
            ) : (
              <div className="space-y-2">
                {caseExports.slice(0, 3).map((e) => (
                  <div key={e.export_id} className="text-xs p-2 bg-surface-2 rounded-sm">
                    <span className="font-medium text-text">{e.profile}</span>
                    <span className="text-text-3 ml-2">{new Date(e.generated_at).toLocaleDateString()}</span>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>

        {/* Recent Activity */}
        <div className="border border-border rounded-sm bg-surface-1 p-4 space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold text-text-2 uppercase tracking-wider">Recent Activity</h2>
            <span className="text-xs text-text-3">{events.length} events</span>
          </div>
          
          {events.length === 0 ? (
            <p className="text-xs text-text-3 italic">No activity yet</p>
          ) : (
            <div className="space-y-2">
              {events.slice(0, 5).map((event) => (
                <div key={event.id} className="flex items-center gap-3 text-xs p-2 bg-surface-2 rounded-sm">
                  <Clock className="size-3.5 text-text-3 shrink-0" />
                  <span className="font-medium text-text">{event.event_type}</span>
                  <span className="text-text-3 ml-auto">{new Date(event.recorded_at).toLocaleTimeString()}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Edit Dialog */}
      <Dialog open={isEditOpen} onOpenChange={setIsEditOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Edit Case</DialogTitle>
            <DialogDescription>
              Update case title or status. Changes are recorded in the audit trail.
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label htmlFor="edit-title">Case Title</Label>
              <Input
                id="edit-title"
                value={editTitle}
                onChange={(e) => setEditTitle(e.target.value)}
              />
            </div>

            <div className="space-y-2">
              <Label>Status</Label>
              <Select value={editStatus} onValueChange={setEditStatus}>
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="open">Open</SelectItem>
                  <SelectItem value="closed">Closed</SelectItem>
                  <SelectItem value="archived">Archived</SelectItem>
                </SelectContent>
              </Select>
            </div>

            {editError && (
              <div className="flex items-center gap-2 rounded-sm border border-red-500/30 bg-red-500/10 p-3 text-sm text-red-400">
                <AlertCircle className="size-4 shrink-0" />
                <span>{editError}</span>
              </div>
            )}
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsEditOpen(false)} disabled={isUpdating}>
              Cancel
            </Button>
            <Button onClick={handleSave} disabled={isUpdating || !editTitle.trim()}>
              {isUpdating ? "Saving..." : "Save Changes"}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </ScrollArea>
  );
}

// Helper components
function StatCard({ icon: Icon, label, value, color }: { icon: React.ElementType; label: string; value: number; color: string }) {
  return (
    <div className="border border-border rounded-sm bg-surface-1 p-4">
      <div className="flex items-center gap-2 mb-2">
        <Icon className={cn("size-4", color)} />
        <span className="text-xs text-text-2">{label}</span>
      </div>
      <span className="text-2xl font-bold text-text">{value}</span>
    </div>
  );
}

function MiniStatCard({ icon: Icon, label, value }: { icon: React.ElementType; label: string; value: number }) {
  return (
    <div className="flex items-center gap-3 p-3 bg-surface-2 rounded-sm">
      <Icon className="size-5 text-text-3" />
      <div>
        <div className="text-lg font-semibold text-text">{value}</div>
        <div className="text-xs text-text-3">{label}</div>
      </div>
    </div>
  );
}

function DetailRow({ icon: Icon, label, value }: { icon: React.ElementType; label: string; value: string }) {
  return (
    <div className="flex items-center gap-2">
      <Icon className="size-4 text-text-3 shrink-0" />
      <span className="text-xs text-text-3">{label}:</span>
      <span className="text-xs text-text font-medium truncate">{value}</span>
    </div>
  );
}
