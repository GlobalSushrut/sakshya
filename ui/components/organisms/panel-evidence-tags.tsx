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
  DropdownMenuTrigger,
} from "@/components/atoms/dropdown-menu";
import { Label } from "@/components/atoms/label";
import { Textarea } from "@/components/atoms/textarea";
import {
  Tag,
  Plus,
  X,
  Shield,
  AlertTriangle,
  Lock,
  FileCheck,
  Star,
  Flame,
  Copy,
  Languages,
  EyeOff,
  MoreHorizontal,
  Loader2,
  Check,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface EvidenceTag {
  tag_id: string;
  evidence_id: string;
  tag_category: string;
  tag_value: string;
  confidence: number | null;
  applied_by: string;
  applied_at: string;
  notes: string | null;
}

interface EvidenceTagsPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
  evidenceId?: string;
  onTagsChange?: (tags: EvidenceTag[]) => void;
}

const TAG_CATEGORIES: Record<string, { label: string; icon: React.ElementType; color: string; bgColor: string }> = {
  privilege: { label: "Privilege", icon: Shield, color: "text-red-400", bgColor: "bg-red-500/10 border-red-500/30" },
  relevance: { label: "Relevance", icon: FileCheck, color: "text-green-400", bgColor: "bg-green-500/10 border-green-500/30" },
  confidentiality: { label: "Confidential", icon: Lock, color: "text-yellow-400", bgColor: "bg-yellow-500/10 border-yellow-500/30" },
  responsiveness: { label: "Responsive", icon: Check, color: "text-blue-400", bgColor: "bg-blue-500/10 border-blue-500/30" },
  issue: { label: "Issue", icon: AlertTriangle, color: "text-orange-400", bgColor: "bg-orange-500/10 border-orange-500/30" },
  hot: { label: "Hot Doc", icon: Flame, color: "text-red-500", bgColor: "bg-red-600/10 border-red-600/30" },
  key: { label: "Key Doc", icon: Star, color: "text-yellow-500", bgColor: "bg-yellow-600/10 border-yellow-600/30" },
  duplicate: { label: "Duplicate", icon: Copy, color: "text-gray-400", bgColor: "bg-gray-500/10 border-gray-500/30" },
  foreign_language: { label: "Foreign Language", icon: Languages, color: "text-purple-400", bgColor: "bg-purple-500/10 border-purple-500/30" },
  redact: { label: "Needs Redaction", icon: EyeOff, color: "text-pink-400", bgColor: "bg-pink-500/10 border-pink-500/30" },
  custom: { label: "Custom", icon: Tag, color: "text-text-2", bgColor: "bg-surface-2 border-border" },
};

const PRIVILEGE_VALUES = [
  "Attorney-Client",
  "Work Product",
  "Attorney-Client + Work Product",
  "Common Interest",
  "Not Privileged",
];

const RELEVANCE_VALUES = [
  "Highly Relevant",
  "Relevant",
  "Potentially Relevant",
  "Not Relevant",
  "Needs Review",
];

const RESPONSIVENESS_VALUES = [
  "Responsive",
  "Not Responsive",
  "Partially Responsive",
  "Needs Review",
];

export function EvidenceTagsPanel({ className, evidenceId, onTagsChange, ...props }: EvidenceTagsPanelProps) {
  const { caseId, objects, events } = useCaseWorkspace();
  const [isAddOpen, setIsAddOpen] = React.useState(false);
  const [selectedEvidenceId, setSelectedEvidenceId] = React.useState(evidenceId || "");
  const [isSubmitting, setIsSubmitting] = React.useState(false);

  // Derive tags from the append-only event log
  // Tags would be stored as events or in a separate table synced from events
  const tags: EvidenceTag[] = React.useMemo(() => {
    // Filter events that represent tag additions
    // In the kernel, these would be specific event types like "TagAdded"
    return events
      .filter(e => e.event_type === "TagAdded" || (e.payload as Record<string, unknown>)?.tags)
      .flatMap(e => {
        const payload = e.payload as Record<string, unknown>;
        const eventTags = (payload.tags as string[]) || [];
        return eventTags.map((tag, idx) => ({
          tag_id: `${e.id}_tag_${idx}`,
          evidence_id: (payload.object_id as string) || "",
          tag_category: "custom" as const,
          tag_value: tag,
          confidence: null,
          applied_by: e.recorded_by,
          applied_at: e.recorded_at,
          notes: null,
        }));
      });
  }, [events]);

  const [formData, setFormData] = React.useState({
    tag_category: "relevance",
    tag_value: "",
    notes: "",
  });

  const getValuesForCategory = (category: string): string[] => {
    switch (category) {
      case "privilege": return PRIVILEGE_VALUES;
      case "relevance": return RELEVANCE_VALUES;
      case "responsiveness": return RESPONSIVENESS_VALUES;
      default: return [];
    }
  };

  const handleAddTag = async () => {
    if (!selectedEvidenceId || !formData.tag_value) return;
    
    setIsSubmitting(true);
    try {
      // Call the API to create tag - this appends to the event log
      const { createEvidenceTag } = await import("@/lib/api/client");
      await createEvidenceTag(caseId, {
        evidence_id: selectedEvidenceId,
        tag_category: formData.tag_category as "privilege" | "relevance" | "confidentiality" | "responsiveness" | "issue" | "hot" | "key" | "duplicate" | "foreign_language" | "redact" | "custom",
        tag_value: formData.tag_value,
        notes: formData.notes || undefined,
      });
      
      // Data will refresh via SWR, notify parent if needed
      onTagsChange?.(tags);
      setIsAddOpen(false);
      setFormData({ tag_category: "relevance", tag_value: "", notes: "" });
    } catch (error) {
      console.error("Failed to add tag:", error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleRemoveTag = async (tagId: string) => {
    try {
      // Call the API to delete tag - this appends a removal event to the log
      const { deleteEvidenceTag } = await import("@/lib/api/client");
      await deleteEvidenceTag(caseId, tagId);
      // Data will refresh via SWR
    } catch (error) {
      console.error("Failed to remove tag:", error);
    }
  };

  // Group tags by category
  const tagsByCategory = React.useMemo(() => {
    const grouped: Record<string, EvidenceTag[]> = {};
    for (const tag of tags) {
      if (!grouped[tag.tag_category]) grouped[tag.tag_category] = [];
      grouped[tag.tag_category].push(tag);
    }
    return grouped;
  }, [tags]);

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      {/* Header */}
      <div className="flex items-center justify-between p-3 border-b border-border">
        <div className="flex items-center gap-2">
          <Tag className="size-4 text-action" />
          <h3 className="text-sm font-semibold text-text">Evidence Tags</h3>
          <Badge variant="outline" className="text-xs">{tags.length}</Badge>
        </div>
        <Button size="sm" onClick={() => setIsAddOpen(true)}>
          <Plus className="size-3.5 mr-1" />
          Add Tag
        </Button>
      </div>

      {/* Quick Tag Buttons */}
      <div className="flex flex-wrap gap-1.5 p-3 border-b border-border bg-surface-2">
        {Object.entries(TAG_CATEGORIES).slice(0, 6).map(([key, config]) => {
          const Icon = config.icon;
          const hasTag = tags.some(t => t.tag_category === key);
          return (
            <Button
              key={key}
              variant={hasTag ? "default" : "outline"}
              size="sm"
              className={cn("h-7 text-xs", hasTag && config.bgColor)}
              onClick={() => {
                if (!hasTag) {
                  setFormData({ ...formData, tag_category: key });
                  setIsAddOpen(true);
                }
              }}
            >
              <Icon className={cn("size-3 mr-1", config.color)} />
              {config.label}
            </Button>
          );
        })}
      </div>

      {/* Tags List */}
      <ScrollArea className="flex-1">
        <div className="p-4 space-y-4">
          {Object.keys(tagsByCategory).length === 0 ? (
            <div className="flex flex-col items-center justify-center py-8 text-text-3">
              <Tag className="size-8 mb-2 opacity-50" />
              <span className="text-sm">No tags applied</span>
              <span className="text-xs mt-1">Add tags to classify and organize evidence</span>
            </div>
          ) : (
            Object.entries(tagsByCategory).map(([category, categoryTags]) => {
              const config = TAG_CATEGORIES[category] || TAG_CATEGORIES.custom;
              const Icon = config.icon;
              
              return (
                <div key={category} className="space-y-2">
                  <div className="flex items-center gap-2 text-xs text-text-2 font-medium uppercase tracking-wider">
                    <Icon className={cn("size-3.5", config.color)} />
                    {config.label}
                  </div>
                  <div className="space-y-1.5">
                    {categoryTags.map((tag) => (
                      <div
                        key={tag.tag_id}
                        className={cn(
                          "flex items-center justify-between p-2.5 rounded-sm border",
                          config.bgColor
                        )}
                      >
                        <div className="flex-1 min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="text-sm font-medium text-text">{tag.tag_value}</span>
                            {tag.confidence && (
                              <Badge variant="outline" className="text-xs">
                                {Math.round(tag.confidence * 100)}% confidence
                              </Badge>
                            )}
                          </div>
                          <div className="flex items-center gap-2 text-xs text-text-3 mt-0.5">
                            <span>by {tag.applied_by}</span>
                            <span>•</span>
                            <span>{new Date(tag.applied_at).toLocaleDateString()}</span>
                          </div>
                          {tag.notes && (
                            <p className="text-xs text-text-2 mt-1 italic">{tag.notes}</p>
                          )}
                        </div>
                        <DropdownMenu>
                          <DropdownMenuTrigger asChild>
                            <Button variant="ghost" size="icon" className="size-7">
                              <MoreHorizontal className="size-4" />
                            </Button>
                          </DropdownMenuTrigger>
                          <DropdownMenuContent align="end">
                            <DropdownMenuItem onClick={() => handleRemoveTag(tag.tag_id)}>
                              <X className="size-4 mr-2" />
                              Remove Tag
                            </DropdownMenuItem>
                          </DropdownMenuContent>
                        </DropdownMenu>
                      </div>
                    ))}
                  </div>
                </div>
              );
            })
          )}
        </div>
      </ScrollArea>

      {/* Add Tag Dialog */}
      <Dialog open={isAddOpen} onOpenChange={setIsAddOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Add Evidence Tag</DialogTitle>
            <DialogDescription>
              Apply a tag to classify this evidence for review and production.
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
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

            <div className="space-y-2">
              <Label>Tag Category</Label>
              <Select 
                value={formData.tag_category} 
                onValueChange={(v) => setFormData({...formData, tag_category: v, tag_value: ""})}
              >
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {Object.entries(TAG_CATEGORIES).map(([key, config]) => (
                    <SelectItem key={key} value={key}>
                      <div className="flex items-center gap-2">
                        <config.icon className={cn("size-4", config.color)} />
                        {config.label}
                      </div>
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="space-y-2">
              <Label>Tag Value <span className="text-red-400">*</span></Label>
              {getValuesForCategory(formData.tag_category).length > 0 ? (
                <Select value={formData.tag_value} onValueChange={(v) => setFormData({...formData, tag_value: v})}>
                  <SelectTrigger>
                    <SelectValue placeholder="Select value" />
                  </SelectTrigger>
                  <SelectContent>
                    {getValuesForCategory(formData.tag_category).map((val) => (
                      <SelectItem key={val} value={val}>{val}</SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              ) : (
                <Input
                  placeholder="Enter tag value"
                  value={formData.tag_value}
                  onChange={(e) => setFormData({...formData, tag_value: e.target.value})}
                />
              )}
            </div>

            <div className="space-y-2">
              <Label>Notes (optional)</Label>
              <Textarea
                placeholder="Add context for this tag..."
                value={formData.notes}
                onChange={(e) => setFormData({...formData, notes: e.target.value})}
                rows={2}
              />
            </div>
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsAddOpen(false)} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button onClick={handleAddTag} disabled={isSubmitting || !formData.tag_value || !selectedEvidenceId}>
              {isSubmitting ? (
                <>
                  <Loader2 className="size-4 mr-2 animate-spin" />
                  Adding...
                </>
              ) : (
                <>
                  <Tag className="size-4 mr-2" />
                  Add Tag
                </>
              )}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
