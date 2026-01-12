"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Label } from "@/components/atoms/label";
import { Textarea } from "@/components/atoms/textarea";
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
  ArrowRight,
  Shield,
  User,
  MapPin,
  FileCheck,
  Loader2,
  AlertTriangle,
  CheckCircle2,
  Hash,
} from "lucide-react";
import type { EvidenceObject } from "@/lib/api/types";

interface CustodyTransferDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  evidence: EvidenceObject | null;
  currentCustodian?: string;
  currentLocation?: string;
  onTransfer: (data: CustodyTransferData) => Promise<void>;
}

export interface CustodyTransferData {
  evidence_id: string;
  event_type: string;
  to_custodian: string;
  to_location: string;
  purpose: string;
  method: string;
  notes: string;
  witness_name: string;
  acknowledge_integrity: boolean;
}

const TRANSFER_TYPES = [
  { value: "transfer", label: "Transfer Custody", description: "Hand off to another custodian" },
  { value: "examination", label: "Examination", description: "Submit for forensic analysis" },
  { value: "storage", label: "Storage", description: "Move to secure storage" },
  { value: "retrieval", label: "Retrieval", description: "Retrieve from storage" },
  { value: "copying", label: "Create Copy", description: "Create forensic copy" },
  { value: "return", label: "Return", description: "Return to original custodian" },
  { value: "release", label: "Release", description: "Release from custody" },
];

export function CustodyTransferDialog({
  open,
  onOpenChange,
  evidence,
  currentCustodian = "Current User",
  currentLocation = "Unknown",
  onTransfer,
}: CustodyTransferDialogProps) {
  const [isSubmitting, setIsSubmitting] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [step, setStep] = React.useState<"form" | "confirm">("form");

  const [formData, setFormData] = React.useState<Omit<CustodyTransferData, "evidence_id">>({
    event_type: "transfer",
    to_custodian: "",
    to_location: "",
    purpose: "",
    method: "",
    notes: "",
    witness_name: "",
    acknowledge_integrity: false,
  });

  const resetForm = () => {
    setFormData({
      event_type: "transfer",
      to_custodian: "",
      to_location: "",
      purpose: "",
      method: "",
      notes: "",
      witness_name: "",
      acknowledge_integrity: false,
    });
    setStep("form");
    setError(null);
  };

  const handleClose = () => {
    resetForm();
    onOpenChange(false);
  };

  const handleSubmit = async () => {
    if (!evidence) return;
    
    setIsSubmitting(true);
    setError(null);

    try {
      await onTransfer({
        evidence_id: evidence.object_id,
        ...formData,
      });
      handleClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to record custody transfer");
    } finally {
      setIsSubmitting(false);
    }
  };

  const selectedType = TRANSFER_TYPES.find(t => t.value === formData.event_type);
  const canProceed = formData.purpose && formData.to_custodian;

  return (
    <Dialog open={open} onOpenChange={handleClose}>
      <DialogContent className="max-w-2xl">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Shield className="size-5 text-action" />
            Record Custody Event
          </DialogTitle>
          <DialogDescription>
            Document evidence handling to maintain chain of custody integrity.
            All transfers are cryptographically logged.
          </DialogDescription>
        </DialogHeader>

        {step === "form" ? (
          <>
            {/* Current State */}
            <div className="border border-border rounded-sm p-3 bg-surface-2">
              <div className="text-xs text-text-2 uppercase tracking-wider mb-2">Current State</div>
              <div className="grid grid-cols-2 gap-4">
                <div>
                  <div className="text-xs text-text-3 mb-0.5">Evidence</div>
                  <div className="text-sm text-text font-medium truncate">
                    {evidence?.canonical_name || evidence?.object_id?.slice(0, 16)}
                  </div>
                  <div className="flex items-center gap-1.5 text-xs text-text-3 mt-1">
                    <Hash className="size-3" />
                    <code className="font-mono">{evidence?.content_hash?.slice(0, 16)}...</code>
                  </div>
                </div>
                <div>
                  <div className="text-xs text-text-3 mb-0.5">Current Custody</div>
                  <div className="flex items-center gap-1.5 text-sm text-text">
                    <User className="size-3.5" />
                    {currentCustodian}
                  </div>
                  <div className="flex items-center gap-1.5 text-xs text-text-3 mt-1">
                    <MapPin className="size-3" />
                    {currentLocation}
                  </div>
                </div>
              </div>
            </div>

            <div className="space-y-4 py-2">
              {/* Transfer Type */}
              <div className="space-y-2">
                <Label>Event Type</Label>
                <Select 
                  value={formData.event_type} 
                  onValueChange={(v) => setFormData({...formData, event_type: v})}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {TRANSFER_TYPES.map((type) => (
                      <SelectItem key={type.value} value={type.value}>
                        <div>
                          <div className="font-medium">{type.label}</div>
                          <div className="text-xs text-text-3">{type.description}</div>
                        </div>
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>

              {/* Transfer Details */}
              <div className="grid grid-cols-2 gap-4">
                <div className="space-y-2">
                  <Label>Transfer To (Custodian) <span className="text-red-400">*</span></Label>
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

              {/* Purpose */}
              <div className="space-y-2">
                <Label>Purpose <span className="text-red-400">*</span></Label>
                <Input
                  placeholder="Reason for this custody event"
                  value={formData.purpose}
                  onChange={(e) => setFormData({...formData, purpose: e.target.value})}
                />
              </div>

              {/* Method & Witness */}
              <div className="grid grid-cols-2 gap-4">
                <div className="space-y-2">
                  <Label>Method</Label>
                  <Input
                    placeholder="How is this being handled?"
                    value={formData.method}
                    onChange={(e) => setFormData({...formData, method: e.target.value})}
                  />
                </div>
                <div className="space-y-2">
                  <Label>Witness</Label>
                  <Input
                    placeholder="Witness name (optional)"
                    value={formData.witness_name}
                    onChange={(e) => setFormData({...formData, witness_name: e.target.value})}
                  />
                </div>
              </div>

              {/* Notes */}
              <div className="space-y-2">
                <Label>Notes</Label>
                <Textarea
                  placeholder="Additional details about this event..."
                  value={formData.notes}
                  onChange={(e) => setFormData({...formData, notes: e.target.value})}
                  rows={2}
                />
              </div>
            </div>

            <DialogFooter>
              <Button variant="ghost" onClick={handleClose}>
                Cancel
              </Button>
              <Button onClick={() => setStep("confirm")} disabled={!canProceed}>
                Review Transfer
                <ArrowRight className="size-4 ml-2" />
              </Button>
            </DialogFooter>
          </>
        ) : (
          <>
            {/* Confirmation Step */}
            <div className="space-y-4 py-2">
              <div className="border border-action/30 rounded-sm p-4 bg-action/5">
                <h4 className="font-semibold text-text mb-3 flex items-center gap-2">
                  <FileCheck className="size-4 text-action" />
                  Confirm Custody Transfer
                </h4>
                
                <div className="space-y-3">
                  {/* Transfer visualization */}
                  <div className="flex items-center justify-between p-3 bg-surface-2 rounded-sm">
                    <div className="text-center">
                      <div className="text-xs text-text-3 mb-1">From</div>
                      <div className="font-medium text-text">{currentCustodian}</div>
                      <div className="text-xs text-text-3">{currentLocation}</div>
                    </div>
                    <ArrowRight className="size-6 text-action mx-4" />
                    <div className="text-center">
                      <div className="text-xs text-text-3 mb-1">To</div>
                      <div className="font-medium text-text">{formData.to_custodian}</div>
                      <div className="text-xs text-text-3">{formData.to_location || "—"}</div>
                    </div>
                  </div>

                  <div className="grid grid-cols-2 gap-3 text-sm">
                    <div>
                      <span className="text-text-3">Type:</span>
                      <span className="text-text ml-2">{selectedType?.label}</span>
                    </div>
                    <div>
                      <span className="text-text-3">Purpose:</span>
                      <span className="text-text ml-2">{formData.purpose}</span>
                    </div>
                    {formData.method && (
                      <div>
                        <span className="text-text-3">Method:</span>
                        <span className="text-text ml-2">{formData.method}</span>
                      </div>
                    )}
                    {formData.witness_name && (
                      <div>
                        <span className="text-text-3">Witness:</span>
                        <span className="text-text ml-2">{formData.witness_name}</span>
                      </div>
                    )}
                  </div>
                </div>
              </div>

              {/* Integrity acknowledgment */}
              <label className="flex items-start gap-3 p-3 border border-border rounded-sm bg-surface-2 cursor-pointer hover:bg-bg transition-colors">
                <input
                  type="checkbox"
                  checked={formData.acknowledge_integrity}
                  onChange={(e) => setFormData({...formData, acknowledge_integrity: e.target.checked})}
                  className="mt-0.5 size-4 rounded border-border"
                />
                <div className="text-sm">
                  <span className="font-medium text-text">I verify that:</span>
                  <ul className="text-text-2 mt-1 space-y-0.5 text-xs">
                    <li>• The evidence has been handled according to proper chain of custody procedures</li>
                    <li>• The integrity of the evidence has been maintained</li>
                    <li>• This transfer is being accurately documented</li>
                  </ul>
                </div>
              </label>

              {error && (
                <div className="flex items-center gap-2 p-3 border border-red-500/30 bg-red-500/10 rounded-sm text-sm text-red-400">
                  <AlertTriangle className="size-4 shrink-0" />
                  {error}
                </div>
              )}
            </div>

            <DialogFooter>
              <Button variant="ghost" onClick={() => setStep("form")} disabled={isSubmitting}>
                Back
              </Button>
              <Button 
                onClick={handleSubmit} 
                disabled={isSubmitting || !formData.acknowledge_integrity}
              >
                {isSubmitting ? (
                  <>
                    <Loader2 className="size-4 mr-2 animate-spin" />
                    Recording...
                  </>
                ) : (
                  <>
                    <CheckCircle2 className="size-4 mr-2" />
                    Confirm Transfer
                  </>
                )}
              </Button>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}
