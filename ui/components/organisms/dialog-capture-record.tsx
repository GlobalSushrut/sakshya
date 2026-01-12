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
import { Calendar, PenTool, Hash, ShieldCheck } from "lucide-react";

interface CaptureRecordDialogProps {
  isOpen: boolean;
  onClose: () => void;
  type?: "note" | "interview" | "milestone";
}

export function CaptureRecordDialog({ isOpen, onClose, type = "note" }: CaptureRecordDialogProps) {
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
      <DialogContent className="sm:max-w-[500px]">
        <DialogHeader>
          <DialogTitle>
            {type === "note" && "Add Case Note"}
            {type === "interview" && "Log Interview / Interaction"}
            {type === "milestone" && "Record Milestone"}
          </DialogTitle>
          <DialogDescription>
            Create an immutable record in the case timeline.
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit} className="grid gap-4 py-4">
          <div className="space-y-2">
            <Label htmlFor="title">Title / Subject</Label>
            <Input id="title" placeholder="e.g. Witness Statement Summary" required autoFocus />
          </div>

          <div className="space-y-2">
            <Label htmlFor="body">Details</Label>
            <Textarea 
              id="body" 
              placeholder="Enter detailed observations..." 
              className="min-h-[120px]"
              required
            />
          </div>

          <div className="grid grid-cols-2 gap-4">
            <div className="space-y-2">
              <Label>Date & Time</Label>
              <div className="relative">
                <Calendar className="absolute left-2.5 top-2.5 size-4 text-text-3" />
                <Input type="datetime-local" className="pl-9" defaultValue="2026-01-10T14:30" />
              </div>
            </div>
            
            {type === "interview" && (
              <div className="space-y-2">
                <Label>Channel</Label>
                <Select defaultValue="in-person">
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="in-person">In Person</SelectItem>
                    <SelectItem value="phone">Phone Call</SelectItem>
                    <SelectItem value="email">Email</SelectItem>
                    <SelectItem value="other">Other</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            )}

            {type === "milestone" && (
              <div className="space-y-2">
                <Label>Outcome</Label>
                <Select defaultValue="pending">
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="pending">Pending</SelectItem>
                    <SelectItem value="achieved">Achieved</SelectItem>
                    <SelectItem value="blocked">Blocked</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            )}
          </div>

          <div className="space-y-2">
            <Label htmlFor="tags">Tags (Comma separated)</Label>
            <div className="relative">
              <Hash className="absolute left-2.5 top-2.5 size-4 text-text-3" />
              <Input id="tags" placeholder="witness, vehicle, suspect" className="pl-9" />
            </div>
          </div>
          
          <div className="flex items-center gap-2 text-[10px] text-text-3 pt-2">
            <ShieldCheck className="size-3 text-action" />
            <span>This entry will be cryptographically signed by your identity key.</span>
          </div>

          <DialogFooter className="pt-2">
            <Button type="button" variant="ghost" onClick={onClose} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button type="submit" disabled={isSubmitting}>
              {isSubmitting ? "Signing..." : "Commit Record"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
