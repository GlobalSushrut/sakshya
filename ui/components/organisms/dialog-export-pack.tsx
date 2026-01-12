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
import { Label } from "@/components/atoms/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/atoms/select";
import { ShieldCheck, FileArchive } from "lucide-react";

interface ExportPackDialogProps {
  isOpen: boolean;
  onClose: () => void;
}

export function ExportPackDialog({ isOpen, onClose }: ExportPackDialogProps) {
  const [isSubmitting, setIsSubmitting] = React.useState(false);

  const handleSubmit = () => {
    setIsSubmitting(true);
    // Mock export generation
    setTimeout(() => {
      setIsSubmitting(false);
      onClose();
    }, 2000);
  };

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Generate Export Pack</DialogTitle>
          <DialogDescription>
            Create a cryptographically sealed package of case evidence.
          </DialogDescription>
        </DialogHeader>

        <div className="grid gap-6 py-4">
          <div className="space-y-2">
            <Label>Export Profile</Label>
            <Select defaultValue="full_audit">
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="full_audit">Full Audit Pack (Default)</SelectItem>
                <SelectItem value="disclosure">Disclosure Report (PDF)</SelectItem>
                <SelectItem value="media_only">Media Assets Only</SelectItem>
                <SelectItem value="json_dump">Raw JSON Dump</SelectItem>
              </SelectContent>
            </Select>
            <p className="text-[10px] text-text-3">
              Includes all evidence, metadata, and verification chains.
            </p>
          </div>

          <div className="space-y-2">
            <Label>Target Version</Label>
            <Select defaultValue="current">
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="current">Current State (Head)</SelectItem>
                <SelectItem value="v0.3.0">v0.3.0 (Tag: Review)</SelectItem>
                <SelectItem value="v0.2.0">v0.2.0 (Tag: Genesis)</SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div className="rounded-sm bg-surface-2 border border-border p-3 flex items-start gap-3">
            <ShieldCheck className="size-5 text-action shrink-0 mt-0.5" />
            <div className="space-y-1">
              <p className="text-xs font-medium text-text">Chain of Custody Guarantee</p>
              <p className="text-[10px] text-text-2 leading-relaxed">
                The generated package will include a manifest signed by your identity key. 
                Any modification to the exported files will invalidate the seal.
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
                <FileArchive className="mr-2 size-3.5 animate-pulse" />
                Generating...
              </>
            ) : (
              <>
                <FileArchive className="mr-2 size-3.5" />
                Generate Pack
              </>
            )}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
