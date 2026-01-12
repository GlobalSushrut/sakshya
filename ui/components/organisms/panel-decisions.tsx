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
import { DecisionItem } from "@/components/molecules/card-decision-item";
import { Plus, Filter, LayoutGrid, List as ListIcon, AlertCircle } from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface DecisionsPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function DecisionsPanel({ className, ...props }: DecisionsPanelProps) {
  const [view, setView] = React.useState<"list" | "board">("board");
  const { addNote, isAddingRecord, refreshEvents } = useCaseWorkspace();

  const [isNewHypothesisOpen, setIsNewHypothesisOpen] = React.useState(false);
  const [hypothesisTitle, setHypothesisTitle] = React.useState("");
  const [hypothesisBody, setHypothesisBody] = React.useState("");
  const [hypothesisError, setHypothesisError] = React.useState<string | null>(null);

  const handleCreateHypothesis = async () => {
    if (!addNote) return;
    setHypothesisError(null);

    try {
      await addNote({
        title: hypothesisTitle.trim(),
        body: hypothesisBody.trim(),
        tags: ["hypothesis"],
      });
      refreshEvents();
      setHypothesisTitle("");
      setHypothesisBody("");
      setIsNewHypothesisOpen(false);
    } catch (err) {
      setHypothesisError(err instanceof Error ? err.message : "Failed to create hypothesis");
    }
  };

  return (
    <div className={cn("flex flex-col h-full bg-surface-2", className)} {...props}>
      {/* Toolbar */}
      <div className="flex items-center justify-between p-2 border-b border-border bg-surface-1 h-10 shrink-0">
        <div className="flex items-center gap-2">
          <div className="flex items-center bg-surface-2 rounded-sm p-0.5 border border-border">
            <Button 
              variant={view === "board" ? "default" : "ghost"} 
              size="icon" 
              className="h-6 w-6 rounded-sm"
              onClick={() => setView("board")}
              title="Board View"
            >
              <LayoutGrid className="size-3.5" />
            </Button>
            <Button 
              variant={view === "list" ? "default" : "ghost"} 
              size="icon" 
              className="h-6 w-6 rounded-sm"
              onClick={() => setView("list")}
              title="List View"
            >
              <ListIcon className="size-3.5" />
            </Button>
          </div>
          <div className="h-4 w-[1px] bg-border" />
          <div className="relative">
            <Filter className="absolute left-2 top-1/2 -translate-y-1/2 size-3.5 text-text-3" />
            <Input 
              placeholder="Filter decisions..." 
              className="h-7 w-[200px] pl-8 text-xs bg-surface-2"
            />
          </div>
        </div>

        <Button size="sm" className="h-7 text-xs" onClick={() => setIsNewHypothesisOpen(true)}>
          <Plus className="mr-1.5 size-3.5" />
          New Hypothesis
        </Button>
      </div>

      {/* Content */}
      <ScrollArea className="flex-1">
        <div className="p-4 h-full">
          {view === "board" ? (
            <div className="flex h-full gap-4 overflow-x-auto pb-4">
              {/* Column: Pending */}
              <div className="flex flex-col w-[300px] shrink-0 gap-3">
                <div className="flex items-center justify-between px-1">
                  <span className="text-xs font-semibold text-text-2 uppercase tracking-wider">Hypotheses</span>
                  <span className="bg-surface-2 text-text-2 text-[10px] px-1.5 py-0.5 rounded-full font-mono">2</span>
                </div>
                <div className="flex flex-col gap-2">
                  <DecisionItem 
                    title="Suspect vehicle was modified post-incident"
                    status="pending"
                    evidenceCount={3}
                  />
                  <DecisionItem 
                    title="Second accomplice present at North Gate"
                    status="pending"
                    evidenceCount={1}
                  />
                </div>
              </div>

              {/* Column: Approved/Verified */}
              <div className="flex flex-col w-[300px] shrink-0 gap-3">
                <div className="flex items-center justify-between px-1">
                  <span className="text-xs font-semibold text-text-2 uppercase tracking-wider text-ok">Verified Facts</span>
                  <span className="bg-surface-2 text-text-2 text-[10px] px-1.5 py-0.5 rounded-full font-mono">1</span>
                </div>
                <div className="flex flex-col gap-2">
                   <DecisionItem 
                    title="Entry via North Entrance confirmed by CCTV"
                    status="approved"
                    evidenceCount={5}
                  />
                </div>
              </div>

               {/* Column: Rejected */}
               <div className="flex flex-col w-[300px] shrink-0 gap-3">
                <div className="flex items-center justify-between px-1">
                  <span className="text-xs font-semibold text-text-2 uppercase tracking-wider text-error">Discarded</span>
                  <span className="bg-surface-2 text-text-2 text-[10px] px-1.5 py-0.5 rounded-full font-mono">1</span>
                </div>
                <div className="flex flex-col gap-2">
                   <DecisionItem 
                    title="Insider threat from IT department"
                    status="rejected"
                    evidenceCount={0}
                  />
                </div>
              </div>
            </div>
          ) : (
            <div className="flex flex-col gap-2 max-w-3xl mx-auto">
               <DecisionItem 
                  title="Suspect vehicle was modified post-incident"
                  status="pending"
                  evidenceCount={3}
                />
                <DecisionItem 
                  title="Second accomplice present at North Gate"
                  status="pending"
                  evidenceCount={1}
                />
                <DecisionItem 
                  title="Entry via North Entrance confirmed by CCTV"
                  status="approved"
                  evidenceCount={5}
                />
                <DecisionItem 
                  title="Insider threat from IT department"
                  status="rejected"
                  evidenceCount={0}
                />
            </div>
          )}
        </div>
      </ScrollArea>

      <Dialog open={isNewHypothesisOpen} onOpenChange={setIsNewHypothesisOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>New Hypothesis</DialogTitle>
            <DialogDescription>
              Create a hypothesis and record it in the case timeline.
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label htmlFor="hyp-title">Hypothesis</Label>
              <Input
                id="hyp-title"
                placeholder="e.g. Suspect entered via north gate"
                value={hypothesisTitle}
                onChange={(e) => setHypothesisTitle(e.target.value)}
              />
            </div>

            <div className="space-y-2">
              <Label htmlFor="hyp-body">Details / reasoning</Label>
              <Textarea
                id="hyp-body"
                placeholder="Write supporting reasoning, references to evidence IDs, and next steps..."
                value={hypothesisBody}
                onChange={(e) => setHypothesisBody(e.target.value)}
                className="min-h-[120px]"
              />
            </div>

            {hypothesisError && (
              <div className="flex items-center gap-2 rounded-sm border border-red-500/30 bg-red-500/10 p-3 text-sm text-red-400">
                <AlertCircle className="size-4 shrink-0" />
                <span>{hypothesisError}</span>
              </div>
            )}
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsNewHypothesisOpen(false)} disabled={isAddingRecord}>
              Cancel
            </Button>
            <Button onClick={handleCreateHypothesis} disabled={isAddingRecord || !hypothesisTitle.trim()}>
              {isAddingRecord ? "Creating..." : "Create"}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
