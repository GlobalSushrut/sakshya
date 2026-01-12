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
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/atoms/dropdown-menu";
import { Label } from "@/components/atoms/label";
import { Textarea } from "@/components/atoms/textarea";
import {
  Scale,
  Plus,
  Shield,
  Calendar,
  User,
  Users,
  MoreHorizontal,
  CheckCircle,
  XCircle,
  Clock,
  AlertTriangle,
  FileText,
  Loader2,
  Ban,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface LegalHold {
  hold_id: string;
  hold_name: string;
  hold_type: string;
  description: string | null;
  scope_notes: string | null;
  issued_by: string;
  issued_at: string;
  effective_from: string;
  released_by: string | null;
  released_at: string | null;
  release_reason: string | null;
  status: string;
  custodian_count: number;
}

interface Custodian {
  custodian_id: string;
  name: string;
  custodian_type: string;
  department: string | null;
  organization: string | null;
  contact_email: string | null;
  acknowledged_at: string | null;
  status: string;
}

interface LegalHoldsPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

const HOLD_TYPE_CONFIG: Record<string, { label: string; color: string }> = {
  litigation: { label: "Litigation", color: "text-red-400" },
  regulatory: { label: "Regulatory", color: "text-orange-400" },
  investigation: { label: "Investigation", color: "text-yellow-400" },
  audit: { label: "Audit", color: "text-blue-400" },
  preservation: { label: "Preservation", color: "text-purple-400" },
};

const STATUS_CONFIG: Record<string, { label: string; icon: React.ElementType; color: string }> = {
  active: { label: "Active", icon: Shield, color: "text-green-400" },
  released: { label: "Released", icon: CheckCircle, color: "text-gray-400" },
  expired: { label: "Expired", icon: Clock, color: "text-yellow-400" },
  superseded: { label: "Superseded", icon: Ban, color: "text-orange-400" },
};

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleDateString("en-US", {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

export function LegalHoldsPanel({ className, ...props }: LegalHoldsPanelProps) {
  const { caseId, events } = useCaseWorkspace();
  const [isAddHoldOpen, setIsAddHoldOpen] = React.useState(false);
  const [isAddCustodianOpen, setIsAddCustodianOpen] = React.useState(false);
  const [selectedHold, setSelectedHold] = React.useState<LegalHold | null>(null);
  const [isSubmitting, setIsSubmitting] = React.useState(false);

  // Derive legal holds from the append-only event log
  // In kernel vision, holds would be tracked via events like "LegalHoldIssued", "LegalHoldReleased"
  const holds: LegalHold[] = React.useMemo(() => {
    const holdEvents = events.filter(e => 
      e.event_type.includes("Hold") || 
      e.event_type === "LegalHoldIssued" ||
      e.event_type === "LegalHoldReleased"
    );
    
    // Build holds from events (empty if no hold events exist)
    const holdsMap = new Map<string, LegalHold>();
    for (const e of holdEvents) {
      const payload = e.payload as Record<string, unknown>;
      const holdId = (payload.hold_id as string) || e.id;
      
      if (e.event_type === "LegalHoldIssued" || e.event_type.includes("HoldCreated")) {
        holdsMap.set(holdId, {
          hold_id: holdId,
          hold_name: (payload.hold_name as string) || "",
          hold_type: (payload.hold_type as string) || "litigation",
          description: (payload.description as string) || null,
          scope_notes: (payload.scope_notes as string) || null,
          issued_by: e.recorded_by,
          issued_at: e.recorded_at,
          effective_from: e.recorded_at,
          released_by: null,
          released_at: null,
          release_reason: null,
          status: "active",
          custodian_count: 0,
        });
      } else if (e.event_type === "LegalHoldReleased" || e.event_type.includes("HoldReleased")) {
        const existing = holdsMap.get(holdId);
        if (existing) {
          existing.status = "released";
          existing.released_by = e.recorded_by;
          existing.released_at = e.recorded_at;
          existing.release_reason = (payload.release_reason as string) || null;
        }
      }
    }
    
    return Array.from(holdsMap.values());
  }, [events]);

  // Derive custodians from the append-only event log
  const custodians: Custodian[] = React.useMemo(() => {
    const custodianEvents = events.filter(e => 
      e.event_type.includes("Custodian") ||
      e.event_type === "CustodianAdded" ||
      e.event_type === "CustodianAcknowledged"
    );
    
    const custodiansMap = new Map<string, Custodian>();
    for (const e of custodianEvents) {
      const payload = e.payload as Record<string, unknown>;
      const custodianId = (payload.custodian_id as string) || e.id;
      
      if (e.event_type === "CustodianAdded" || e.event_type.includes("CustodianCreated")) {
        custodiansMap.set(custodianId, {
          custodian_id: custodianId,
          name: (payload.name as string) || "",
          custodian_type: (payload.custodian_type as string) || "person",
          department: (payload.department as string) || null,
          organization: (payload.organization as string) || null,
          contact_email: (payload.contact_email as string) || null,
          acknowledged_at: null,
          status: "pending",
        });
      } else if (e.event_type === "CustodianAcknowledged") {
        const existing = custodiansMap.get(custodianId);
        if (existing) {
          existing.status = "acknowledged";
          existing.acknowledged_at = e.recorded_at;
        }
      }
    }
    
    return Array.from(custodiansMap.values());
  }, [events]);

  const [holdForm, setHoldForm] = React.useState({
    hold_name: "",
    hold_type: "litigation",
    description: "",
    scope_notes: "",
  });

  const [custodianForm, setCustodianForm] = React.useState({
    name: "",
    custodian_type: "person",
    department: "",
    organization: "",
    contact_email: "",
  });

  const handleAddHold = async () => {
    if (!holdForm.hold_name) return;
    setIsSubmitting(true);
    try {
      // Call the API to create legal hold - this appends to the event log
      const { createLegalHold } = await import("@/lib/api/client");
      await createLegalHold(caseId, {
        hold_name: holdForm.hold_name,
        hold_type: holdForm.hold_type as "litigation" | "regulatory" | "investigation" | "audit" | "preservation",
        description: holdForm.description || undefined,
        scope_notes: holdForm.scope_notes || undefined,
      });
      
      // Data will refresh via SWR
      setIsAddHoldOpen(false);
      setHoldForm({ hold_name: "", hold_type: "litigation", description: "", scope_notes: "" });
    } catch (error) {
      console.error("Failed to create legal hold:", error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleReleaseHold = async (holdId: string) => {
    try {
      // Call the API to release hold - this appends a release event to the log
      const { releaseLegalHold } = await import("@/lib/api/client");
      await releaseLegalHold(caseId, holdId, {
        release_reason: "Released by user",
      });
      // Data will refresh via SWR
    } catch (error) {
      console.error("Failed to release legal hold:", error);
    }
  };

  const handleAddCustodian = async () => {
    if (!custodianForm.name || !selectedHold) return;
    setIsSubmitting(true);
    try {
      // Call the API to create custodian - this appends to the event log
      const { createCustodian } = await import("@/lib/api/client");
      await createCustodian(caseId, {
        legal_hold_id: selectedHold.hold_id,
        custodian_type: custodianForm.custodian_type as "person" | "system" | "department" | "third_party" | "device" | "location",
        name: custodianForm.name,
        department: custodianForm.department || undefined,
        organization: custodianForm.organization || undefined,
        contact_email: custodianForm.contact_email || undefined,
      });
      
      // Data will refresh via SWR
      setIsAddCustodianOpen(false);
      setCustodianForm({ name: "", custodian_type: "person", department: "", organization: "", contact_email: "" });
    } catch (error) {
      console.error("Failed to add custodian:", error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const activeHolds = holds.filter(h => h.status === "active");
  const releasedHolds = holds.filter(h => h.status !== "active");

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      {/* Header */}
      <div className="flex items-center justify-between p-3 border-b border-border">
        <div className="flex items-center gap-2">
          <Scale className="size-4 text-action" />
          <h3 className="text-sm font-semibold text-text">Legal Holds</h3>
          <Badge variant="pending" className="text-xs">{activeHolds.length} active</Badge>
        </div>
        <Button size="sm" onClick={() => setIsAddHoldOpen(true)}>
          <Plus className="size-3.5 mr-1" />
          Issue Hold
        </Button>
      </div>

      {/* Stats Bar */}
      <div className="flex items-center gap-4 p-3 border-b border-border bg-surface-2 text-xs">
        <div className="flex items-center gap-1.5">
          <Shield className="size-3.5 text-green-400" />
          <span className="text-text-2">{activeHolds.length} Active</span>
        </div>
        <div className="flex items-center gap-1.5">
          <CheckCircle className="size-3.5 text-gray-400" />
          <span className="text-text-2">{releasedHolds.length} Released</span>
        </div>
        <div className="flex items-center gap-1.5">
          <Users className="size-3.5 text-action" />
          <span className="text-text-2">{custodians.length} Custodians</span>
        </div>
      </div>

      <ScrollArea className="flex-1">
        <div className="p-4 space-y-6">
          {/* Active Holds */}
          {activeHolds.length > 0 && (
            <div className="space-y-3">
              <h4 className="text-xs font-semibold text-text-2 uppercase tracking-wider flex items-center gap-2">
                <Shield className="size-3.5 text-green-400" />
                Active Holds
              </h4>
              {activeHolds.map((hold) => (
                <HoldCard
                  key={hold.hold_id}
                  hold={hold}
                  onRelease={() => handleReleaseHold(hold.hold_id)}
                  onAddCustodian={() => {
                    setSelectedHold(hold);
                    setIsAddCustodianOpen(true);
                  }}
                  onViewCustodians={() => setSelectedHold(hold)}
                />
              ))}
            </div>
          )}

          {/* Released Holds */}
          {releasedHolds.length > 0 && (
            <div className="space-y-3">
              <h4 className="text-xs font-semibold text-text-2 uppercase tracking-wider flex items-center gap-2">
                <CheckCircle className="size-3.5 text-gray-400" />
                Released Holds
              </h4>
              {releasedHolds.map((hold) => (
                <HoldCard
                  key={hold.hold_id}
                  hold={hold}
                  onRelease={() => {}}
                  onAddCustodian={() => {}}
                  onViewCustodians={() => setSelectedHold(hold)}
                />
              ))}
            </div>
          )}

          {holds.length === 0 && (
            <div className="flex flex-col items-center justify-center py-8 text-text-3">
              <Scale className="size-8 mb-2 opacity-50" />
              <span className="text-sm">No legal holds issued</span>
              <span className="text-xs mt-1">Issue a legal hold to preserve evidence</span>
            </div>
          )}
        </div>
      </ScrollArea>

      {/* Add Hold Dialog */}
      <Dialog open={isAddHoldOpen} onOpenChange={setIsAddHoldOpen}>
        <DialogContent className="max-w-lg">
          <DialogHeader>
            <DialogTitle>Issue Legal Hold</DialogTitle>
            <DialogDescription>
              Create a new legal hold to preserve evidence and notify custodians.
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label>Hold Name <span className="text-red-400">*</span></Label>
              <Input
                placeholder="e.g., Smith v. Corporation - Document Preservation"
                value={holdForm.hold_name}
                onChange={(e) => setHoldForm({...holdForm, hold_name: e.target.value})}
              />
            </div>

            <div className="space-y-2">
              <Label>Hold Type</Label>
              <Select value={holdForm.hold_type} onValueChange={(v) => setHoldForm({...holdForm, hold_type: v})}>
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {Object.entries(HOLD_TYPE_CONFIG).map(([key, config]) => (
                    <SelectItem key={key} value={key}>{config.label}</SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="space-y-2">
              <Label>Description</Label>
              <Textarea
                placeholder="Brief description of the legal hold..."
                value={holdForm.description}
                onChange={(e) => setHoldForm({...holdForm, description: e.target.value})}
                rows={2}
              />
            </div>

            <div className="space-y-2">
              <Label>Scope Notes</Label>
              <Textarea
                placeholder="Define what data/documents should be preserved..."
                value={holdForm.scope_notes}
                onChange={(e) => setHoldForm({...holdForm, scope_notes: e.target.value})}
                rows={3}
              />
            </div>
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsAddHoldOpen(false)} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button onClick={handleAddHold} disabled={isSubmitting || !holdForm.hold_name}>
              {isSubmitting ? (
                <>
                  <Loader2 className="size-4 mr-2 animate-spin" />
                  Issuing...
                </>
              ) : (
                <>
                  <Scale className="size-4 mr-2" />
                  Issue Hold
                </>
              )}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* Add Custodian Dialog */}
      <Dialog open={isAddCustodianOpen} onOpenChange={setIsAddCustodianOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Add Custodian</DialogTitle>
            <DialogDescription>
              Add a data custodian to the legal hold: {selectedHold?.hold_name}
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <Label>Name <span className="text-red-400">*</span></Label>
                <Input
                  placeholder="Full name"
                  value={custodianForm.name}
                  onChange={(e) => setCustodianForm({...custodianForm, name: e.target.value})}
                />
              </div>
              <div className="space-y-2">
                <Label>Type</Label>
                <Select value={custodianForm.custodian_type} onValueChange={(v) => setCustodianForm({...custodianForm, custodian_type: v})}>
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="person">Person</SelectItem>
                    <SelectItem value="system">System</SelectItem>
                    <SelectItem value="department">Department</SelectItem>
                    <SelectItem value="third_party">Third Party</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            </div>

            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <Label>Department</Label>
                <Input
                  placeholder="Department name"
                  value={custodianForm.department}
                  onChange={(e) => setCustodianForm({...custodianForm, department: e.target.value})}
                />
              </div>
              <div className="space-y-2">
                <Label>Organization</Label>
                <Input
                  placeholder="Organization name"
                  value={custodianForm.organization}
                  onChange={(e) => setCustodianForm({...custodianForm, organization: e.target.value})}
                />
              </div>
            </div>

            <div className="space-y-2">
              <Label>Contact Email</Label>
              <Input
                type="email"
                placeholder="email@example.com"
                value={custodianForm.contact_email}
                onChange={(e) => setCustodianForm({...custodianForm, contact_email: e.target.value})}
              />
            </div>
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsAddCustodianOpen(false)} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button onClick={handleAddCustodian} disabled={isSubmitting || !custodianForm.name}>
              {isSubmitting ? (
                <>
                  <Loader2 className="size-4 mr-2 animate-spin" />
                  Adding...
                </>
              ) : (
                <>
                  <User className="size-4 mr-2" />
                  Add Custodian
                </>
              )}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

// Hold Card Component
interface HoldCardProps {
  hold: LegalHold;
  onRelease: () => void;
  onAddCustodian: () => void;
  onViewCustodians: () => void;
}

function HoldCard({ hold, onRelease, onAddCustodian, onViewCustodians }: HoldCardProps) {
  const statusConfig = STATUS_CONFIG[hold.status] || STATUS_CONFIG.active;
  const typeConfig = HOLD_TYPE_CONFIG[hold.hold_type] || HOLD_TYPE_CONFIG.litigation;
  const StatusIcon = statusConfig.icon;

  return (
    <div className={cn(
      "border rounded-sm p-4",
      hold.status === "active" 
        ? "border-green-500/30 bg-green-500/5" 
        : "border-border bg-surface-2"
    )}>
      <div className="flex items-start justify-between mb-3">
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 mb-1">
            <Badge variant={hold.status === "active" ? "verified" : "outline"} className="text-xs">
              <StatusIcon className={cn("size-3 mr-1", statusConfig.color)} />
              {statusConfig.label}
            </Badge>
            <Badge variant="outline" className={cn("text-xs", typeConfig.color)}>
              {typeConfig.label}
            </Badge>
          </div>
          <h4 className="font-medium text-text truncate">{hold.hold_name}</h4>
          {hold.description && (
            <p className="text-xs text-text-2 mt-1">{hold.description}</p>
          )}
        </div>
        
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" className="size-8">
              <MoreHorizontal className="size-4" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onClick={onViewCustodians}>
              <Users className="size-4 mr-2" />
              View Custodians ({hold.custodian_count})
            </DropdownMenuItem>
            {hold.status === "active" && (
              <>
                <DropdownMenuItem onClick={onAddCustodian}>
                  <User className="size-4 mr-2" />
                  Add Custodian
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem onClick={onRelease} className="text-yellow-400">
                  <XCircle className="size-4 mr-2" />
                  Release Hold
                </DropdownMenuItem>
              </>
            )}
          </DropdownMenuContent>
        </DropdownMenu>
      </div>

      <div className="grid grid-cols-2 gap-2 text-xs">
        <div className="flex items-center gap-1.5 text-text-3">
          <User className="size-3" />
          <span>Issued by: {hold.issued_by}</span>
        </div>
        <div className="flex items-center gap-1.5 text-text-3">
          <Calendar className="size-3" />
          <span>{formatDate(hold.issued_at)}</span>
        </div>
        <div className="flex items-center gap-1.5 text-text-3">
          <Users className="size-3" />
          <span>{hold.custodian_count} custodians</span>
        </div>
        {hold.released_at && (
          <div className="flex items-center gap-1.5 text-text-3">
            <CheckCircle className="size-3" />
            <span>Released: {formatDate(hold.released_at)}</span>
          </div>
        )}
      </div>

      {hold.scope_notes && (
        <div className="mt-3 pt-3 border-t border-border">
          <div className="flex items-center gap-1.5 text-xs text-text-2 mb-1">
            <FileText className="size-3" />
            <span className="font-medium">Scope</span>
          </div>
          <p className="text-xs text-text-3">{hold.scope_notes}</p>
        </div>
      )}
    </div>
  );
}
