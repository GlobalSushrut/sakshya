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
import { GitCommit, ShieldCheck } from "lucide-react";

interface FinalizeVersionDialogProps {
  isOpen: boolean;
  onClose: () => void;
}

export function FinalizeVersionDialog({ isOpen, onClose }: FinalizeVersionDialogProps) {
  const [isSubmitting, setIsSubmitting] = React.useState(false);

  const handleSubmit = () => {
    setIsSubmitting(true);
    // Mock version finalization
    setTimeout(() => {
      setIsSubmitting(false);
      onClose();
    }, 1500);
  };

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Finalize Version</DialogTitle>
          <DialogDescription>
            Create an immutable snapshot of the current case state.
          </DialogDescription>
        </DialogHeader>

        <div className="grid gap-6 py-4">
          <div className="space-y-2">
            <Label htmlFor="purpose">Purpose / Tag</Label>
            <Input id="purpose" placeholder="e.g. v0.3.0 - Pre-Trial Review" />
          </div>

          <div className="space-y-2">
            <Label htmlFor="message">Commit Message</Label>
            <Textarea 
              id="message" 
              placeholder="Describe the changes or milestone reached..." 
              className="min-h-[80px]"
            />
          </div>

          <div className="rounded-sm bg-surface-2 border border-border p-3 flex items-start gap-3">
            <ShieldCheck className="size-5 text-action shrink-0 mt-0.5" />
            <div className="space-y-1">
              <p className="text-xs font-medium text-text">Cryptographic Snapshot</p>
              <p className="text-[10px] text-text-2 leading-relaxed">
                This action will calculate the Merkle root of all current evidence and events. 
                The resulting hash will be signed by your identity key.
              </p>
            </div>
          </div>
        </div>

        <DialogFooter>
          <Button variant="ghost" onClick={onClose} disabled={isSubmitting}>
            Cancel
          </Button>
          <Button onClick={handleSubmit} disabled={isSubmitting}>
            {isSubmitting ? (
              <>
                <GitCommit className="mr-2 size-3.5 animate-spin" />
                Finalizing...
              </>
            ) : (
              <>
                <GitCommit className="mr-2 size-3.5" />
                Create Snapshot
              </>
            )}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
