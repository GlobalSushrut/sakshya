"use client";

import * as React from "react";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/atoms/dialog";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Label } from "@/components/atoms/label";
import { Textarea } from "@/components/atoms/textarea";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/atoms/select";
import { Send, ShieldCheck } from "lucide-react";

interface ReleaseLogDialogProps {
  isOpen: boolean;
  onClose: () => void;
}

export function ReleaseLogDialog({ isOpen, onClose }: ReleaseLogDialogProps) {
  const [isSubmitting, setIsSubmitting] = React.useState(false);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    setIsSubmitting(true);
    // Mock submission
    setTimeout(() => {
      setIsSubmitting(false);
      onClose();
    }, 1000);
  };

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Log Data Release</DialogTitle>
          <DialogDescription>
            Record an external disclosure of case evidence.
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit} className="grid gap-4 py-4">
          <div className="space-y-2">
            <Label htmlFor="recipient">Recipient</Label>
            <Input id="recipient" placeholder="e.g. District Attorney Office" required autoFocus />
          </div>

          <div className="grid grid-cols-2 gap-4">
            <div className="space-y-2">
              <Label>Method</Label>
              <Select defaultValue="email">
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="email">Secure Email</SelectItem>
                  <SelectItem value="portal">Justice Portal</SelectItem>
                  <SelectItem value="physical">Physical Media</SelectItem>
                  <SelectItem value="other">Other</SelectItem>
                </SelectContent>
              </Select>
            </div>
            
            <div className="space-y-2">
              <Label htmlFor="ref">Reference ID</Label>
              <Input id="ref" placeholder="e.g. DA-2026-001" />
            </div>
          </div>

          <div className="space-y-2">
            <Label htmlFor="items">Released Items</Label>
            <div className="p-2 bg-surface-2 rounded border border-border text-xs text-text-2">
              <p>• Full Audit Pack (v0.3.0)</p>
              <p>• Disclosure Report (PDF)</p>
            </div>
            <p className="text-[10px] text-text-3">Selected items from the Exports panel.</p>
          </div>

          <div className="space-y-2">
            <Label htmlFor="notes">Notes</Label>
            <Textarea 
              id="notes" 
              placeholder="Additional context about this release..." 
              className="min-h-[80px]"
            />
          </div>

          <div className="rounded-sm bg-surface-2 border border-border p-3 flex items-start gap-3">
            <ShieldCheck className="size-5 text-action shrink-0 mt-0.5" />
            <div className="space-y-1">
              <p className="text-xs font-medium text-text">Chain of Custody</p>
              <p className="text-[10px] text-text-2 leading-relaxed">
                This log entry creates a "Release Receipt" event in the chain, 
                linking the exported hash to the recipient.
              </p>
            </div>
          </div>

          <DialogFooter className="pt-2">
            <Button type="button" variant="ghost" onClick={onClose} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button type="submit" disabled={isSubmitting}>
              {isSubmitting ? "Logging..." : "Confirm Release"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
