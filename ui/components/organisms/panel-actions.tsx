"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Textarea } from "@/components/atoms/textarea";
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
  Plus,
  Flag,
  MessageSquare,
  GitBranch,
  Package,
  Send,
  Loader2,
  AlertCircle,
  Phone,
  Mail,
  Users,
  Calendar,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface ActionsPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function ActionsPanel({ className, ...props }: ActionsPanelProps) {
  const {
    addMilestone,
    addCommunication,
    finalizeVersion,
    generateExport,
    isAddingRecord,
    isFinalizing,
    isGenerating,
    refreshAll,
  } = useCaseWorkspace();

  // Dialog states
  const [milestoneOpen, setMilestoneOpen] = React.useState(false);
  const [commOpen, setCommOpen] = React.useState(false);
  const [versionOpen, setVersionOpen] = React.useState(false);
  const [exportOpen, setExportOpen] = React.useState(false);

  // Milestone form
  const [milestoneTitle, setMilestoneTitle] = React.useState("");
  const [milestoneOutcome, setMilestoneOutcome] = React.useState("");

  // Communication form
  const [commChannel, setCommChannel] = React.useState("phone");
  const [commParticipants, setCommParticipants] = React.useState("");
  const [commSummary, setCommSummary] = React.useState("");

  // Version form
  const [versionLabel, setVersionLabel] = React.useState("");
  const [versionDescription, setVersionDescription] = React.useState("");

  // Export form
  const [exportProfile, setExportProfile] = React.useState("full");

  const [error, setError] = React.useState<string | null>(null);

  // Handlers
  const handleAddMilestone = async () => {
    if (!addMilestone || !milestoneTitle.trim()) return;
    setError(null);
    try {
      await addMilestone({ title: milestoneTitle.trim(), outcome: milestoneOutcome.trim() });
      setMilestoneTitle("");
      setMilestoneOutcome("");
      setMilestoneOpen(false);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to add milestone");
    }
  };

  const handleAddCommunication = async () => {
    if (!addCommunication || !commSummary.trim()) return;
    setError(null);
    try {
      await addCommunication({
        channel: commChannel,
        participants: commParticipants.split(",").map((p) => p.trim()).filter(Boolean),
        summary: commSummary.trim(),
      });
      setCommChannel("phone");
      setCommParticipants("");
      setCommSummary("");
      setCommOpen(false);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to add communication");
    }
  };

  const handleCreateVersion = async () => {
    if (!finalizeVersion || !versionLabel.trim()) return;
    setError(null);
    try {
      await finalizeVersion({ label: versionLabel.trim(), description: versionDescription.trim() });
      setVersionLabel("");
      setVersionDescription("");
      setVersionOpen(false);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create version");
    }
  };

  const handleGenerateExport = async () => {
    if (!generateExport) return;
    setError(null);
    try {
      await generateExport({ profile: exportProfile });
      setExportOpen(false);
      refreshAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to generate export");
    }
  };

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      {/* Header */}
      <div className="flex items-center justify-between p-2 border-b border-border h-10 shrink-0">
        <span className="text-xs font-bold text-text-2 uppercase tracking-wider px-2">
          Quick Actions
        </span>
      </div>

      {/* Actions Grid */}
      <ScrollArea className="flex-1">
        <div className="p-3 space-y-2">
          {/* Record Milestone */}
          <ActionButton
            icon={Flag}
            label="Record Milestone"
            description="Mark case progress"
            color="text-purple-400"
            onClick={() => setMilestoneOpen(true)}
          />

          {/* Log Communication */}
          <ActionButton
            icon={MessageSquare}
            label="Log Communication"
            description="Phone, email, meeting"
            color="text-green-400"
            onClick={() => setCommOpen(true)}
          />

          {/* Create Version */}
          <ActionButton
            icon={GitBranch}
            label="Create Version"
            description="Checkpoint case state"
            color="text-action"
            onClick={() => setVersionOpen(true)}
          />

          {/* Generate Export */}
          <ActionButton
            icon={Package}
            label="Generate Export"
            description="Create evidence package"
            color="text-warn"
            onClick={() => setExportOpen(true)}
          />
        </div>
      </ScrollArea>

      {/* Milestone Dialog */}
      <Dialog open={milestoneOpen} onOpenChange={setMilestoneOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Record Milestone</DialogTitle>
            <DialogDescription>
              Record a significant event or progress in this case.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label>Milestone Title</Label>
              <Input
                placeholder="e.g. Evidence collection completed"
                value={milestoneTitle}
                onChange={(e) => setMilestoneTitle(e.target.value)}
              />
            </div>
            <div className="space-y-2">
              <Label>Outcome / Details</Label>
              <Textarea
                placeholder="Describe what was achieved..."
                value={milestoneOutcome}
                onChange={(e) => setMilestoneOutcome(e.target.value)}
                className="min-h-[100px]"
              />
            </div>
            {error && <ErrorMessage message={error} />}
          </div>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setMilestoneOpen(false)}>Cancel</Button>
            <Button onClick={handleAddMilestone} disabled={isAddingRecord || !milestoneTitle.trim()}>
              {isAddingRecord ? <Loader2 className="mr-2 size-4 animate-spin" /> : <Flag className="mr-2 size-4" />}
              Record Milestone
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* Communication Dialog */}
      <Dialog open={commOpen} onOpenChange={setCommOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Log Communication</DialogTitle>
            <DialogDescription>
              Record a phone call, email, or meeting related to this case.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label>Channel</Label>
              <Select value={commChannel} onValueChange={setCommChannel}>
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="phone">
                    <div className="flex items-center"><Phone className="mr-2 size-4" /> Phone Call</div>
                  </SelectItem>
                  <SelectItem value="email">
                    <div className="flex items-center"><Mail className="mr-2 size-4" /> Email</div>
                  </SelectItem>
                  <SelectItem value="meeting">
                    <div className="flex items-center"><Users className="mr-2 size-4" /> Meeting</div>
                  </SelectItem>
                  <SelectItem value="video">
                    <div className="flex items-center"><Calendar className="mr-2 size-4" /> Video Call</div>
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
            <div className="space-y-2">
              <Label>Participants (comma-separated)</Label>
              <Input
                placeholder="John Doe, Jane Smith"
                value={commParticipants}
                onChange={(e) => setCommParticipants(e.target.value)}
              />
            </div>
            <div className="space-y-2">
              <Label>Summary</Label>
              <Textarea
                placeholder="Brief summary of the communication..."
                value={commSummary}
                onChange={(e) => setCommSummary(e.target.value)}
                className="min-h-[100px]"
              />
            </div>
            {error && <ErrorMessage message={error} />}
          </div>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setCommOpen(false)}>Cancel</Button>
            <Button onClick={handleAddCommunication} disabled={isAddingRecord || !commSummary.trim()}>
              {isAddingRecord ? <Loader2 className="mr-2 size-4 animate-spin" /> : <Send className="mr-2 size-4" />}
              Log Communication
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* Version Dialog */}
      <Dialog open={versionOpen} onOpenChange={setVersionOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Create Version</DialogTitle>
            <DialogDescription>
              Create a checkpoint of the current case state. This captures all evidence and events.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label>Version Label</Label>
              <Input
                placeholder="e.g. v1.0, Initial Submission, Final"
                value={versionLabel}
                onChange={(e) => setVersionLabel(e.target.value)}
              />
            </div>
            <div className="space-y-2">
              <Label>Description</Label>
              <Textarea
                placeholder="Describe this version..."
                value={versionDescription}
                onChange={(e) => setVersionDescription(e.target.value)}
                className="min-h-[100px]"
              />
            </div>
            {error && <ErrorMessage message={error} />}
          </div>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setVersionOpen(false)}>Cancel</Button>
            <Button onClick={handleCreateVersion} disabled={isFinalizing || !versionLabel.trim()}>
              {isFinalizing ? <Loader2 className="mr-2 size-4 animate-spin" /> : <GitBranch className="mr-2 size-4" />}
              Create Version
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* Export Dialog */}
      <Dialog open={exportOpen} onOpenChange={setExportOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Generate Export</DialogTitle>
            <DialogDescription>
              Create a verifiable export package of case evidence.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label>Export Profile</Label>
              <Select value={exportProfile} onValueChange={setExportProfile}>
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="full">Full Export (all evidence + metadata)</SelectItem>
                  <SelectItem value="evidence_only">Evidence Only</SelectItem>
                  <SelectItem value="timeline">Timeline Report</SelectItem>
                  <SelectItem value="summary">Case Summary</SelectItem>
                </SelectContent>
              </Select>
            </div>
            <div className="p-3 bg-surface-2 rounded-sm text-xs text-text-2">
              <p className="font-medium mb-1">Export includes:</p>
              <ul className="list-disc list-inside space-y-0.5">
                <li>All evidence files with integrity hashes</li>
                <li>Complete event timeline</li>
                <li>Verification manifest (seal hash)</li>
                <li>Chain-of-custody proof</li>
              </ul>
            </div>
            {error && <ErrorMessage message={error} />}
          </div>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setExportOpen(false)}>Cancel</Button>
            <Button onClick={handleGenerateExport} disabled={isGenerating}>
              {isGenerating ? <Loader2 className="mr-2 size-4 animate-spin" /> : <Package className="mr-2 size-4" />}
              Generate Export
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

// Action button component
function ActionButton({
  icon: Icon,
  label,
  description,
  color,
  onClick,
}: {
  icon: React.ElementType;
  label: string;
  description: string;
  color: string;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      className="w-full flex items-center gap-3 p-3 border border-border rounded-sm bg-surface-2 hover:bg-bg transition-colors text-left"
    >
      <div className={cn("size-8 rounded-full bg-surface-1 flex items-center justify-center shrink-0", color)}>
        <Icon className="size-4" />
      </div>
      <div className="flex-1 min-w-0">
        <div className="font-medium text-sm text-text">{label}</div>
        <div className="text-xs text-text-3">{description}</div>
      </div>
      <Plus className="size-4 text-text-3" />
    </button>
  );
}

function ErrorMessage({ message }: { message: string }) {
  return (
    <div className="flex items-center gap-2 rounded-sm border border-red-500/30 bg-red-500/10 p-3 text-sm text-red-400">
      <AlertCircle className="size-4 shrink-0" />
      <span>{message}</span>
    </div>
  );
}
