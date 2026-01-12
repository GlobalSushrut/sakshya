"use client"

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { EvidenceCard } from "@/components/molecules/card-evidence";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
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
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/atoms/dropdown-menu";
import { 
  Folder, FolderOpen, FolderPlus, ChevronRight, ChevronDown, Loader2,
  Upload, MoreHorizontal, Image, FileText, Video, Mic, File, Package, GitBranch, ArrowRight
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";
import { FileImportDialog } from "@/components/organisms/dialog-file-import";
import { defaultSessionDurationMs, getSecurityMode, isSessionUnlocked, unlockSession } from "@/lib/security";

interface FileTreeProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

const CATEGORY_DEFS = [
  { id: "photos", name: "Photos & Images", icon: Image, color: "text-blue-400" },
  { id: "documents", name: "Documents", icon: FileText, color: "text-green-400" },
  { id: "videos", name: "Videos", icon: Video, color: "text-purple-400" },
  { id: "audio", name: "Audio Recordings", icon: Mic, color: "text-orange-400" },
  { id: "reports", name: "Reports", icon: File, color: "text-cyan-400" },
  { id: "other", name: "Other Evidence", icon: Package, color: "text-text-2" },
];

function isPhase(v: string): boolean {
  return /^P\d{2}$/i.test(v);
}

function isUpdate(v: string): boolean {
  return /^UP\d{2}$/i.test(v);
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function getEvidenceType(mimeType: string): "image" | "video" | "audio" | "code" | "doc" | "other" {
  if (mimeType.startsWith("image/")) return "image";
  if (mimeType.startsWith("video/")) return "video";
  if (mimeType.startsWith("audio/")) return "audio";
  if (mimeType.includes("pdf") || mimeType.includes("document") || mimeType.includes("text")) return "doc";
  return "other";
}

function getFolderForMimeType(mimeType: string): string {
  if (mimeType.startsWith("image/")) return "photos";
  if (mimeType.startsWith("video/")) return "videos";
  if (mimeType.startsWith("audio/")) return "audio";
  if (mimeType.includes("pdf") || mimeType.includes("document") || mimeType.includes("word")) return "documents";
  if (mimeType.includes("report") || mimeType.includes("text")) return "reports";
  return "other";
}

export function FileTreePanel({ className, ...props }: FileTreeProps) {
  const {
    caseId,
    phase,
    update,
    setPhase,
    setUpdate,
    createNextPhase,
    createNextUpdate,
    addMilestone,
    objects,
    isLoadingObjects,
    selectedObjectId,
    setSelectedObjectId,
    exports: caseExports,
  } = useCaseWorkspace();
  
  const [expanded, setExpanded] = React.useState<Record<string, boolean>>({
    "evidence": true,
    "exports": true,
  });
  const [isImportOpen, setIsImportOpen] = React.useState(false);
  const [targetCategory, setTargetCategory] = React.useState<string | null>(null);
  const [isAddCategoryOpen, setIsAddCategoryOpen] = React.useState(false);
  const [newCategoryName, setNewCategoryName] = React.useState("");
  const customCategoriesKey = React.useMemo(() => `case:${caseId}:custom_categories`, [caseId]);
  const [customCategories, setCustomCategories] = React.useState<string[]>([]);

  React.useEffect(() => {
    try {
      const stored = localStorage.getItem(customCategoriesKey);
      if (stored) setCustomCategories(JSON.parse(stored));
    } catch {
      // ignore
    }
  }, [customCategoriesKey]);

  const saveCustomCategories = React.useCallback(
    (cats: string[]) => {
      setCustomCategories(cats);
      try {
        localStorage.setItem(customCategoriesKey, JSON.stringify(cats));
      } catch {
        // ignore
      }
    },
    [customCategoriesKey]
  );

  const allCategoryIds = React.useMemo(() => {
    const set = new Set<string>([...CATEGORY_DEFS.map((c) => c.id), ...customCategories]);

    // Also include any category discovered from folder_path third segment
    for (const obj of objects) {
      const fp = obj.folder_path || "";
      const parts = fp.split("/").filter(Boolean);
      if (parts.length >= 3) {
        set.add(parts[2]);
      }
    }

    return Array.from(set);
  }, [customCategories, objects]);

  type Tree = Record<string, Record<string, Record<string, typeof objects>>>;

  const tree = React.useMemo<Tree>(() => {
    const t: Tree = {};

    for (const obj of objects) {
      const fp = obj.folder_path || "";
      const parts = fp.split("/").filter(Boolean);

      const p = parts[0] && isPhase(parts[0]) ? parts[0].toUpperCase() : "P00";
      const u = parts[1] && isUpdate(parts[1]) ? parts[1].toUpperCase() : "UP00";
      const c = parts[2] || getFolderForMimeType(obj.mime_type);

      if (!t[p]) t[p] = {};
      if (!t[p][u]) t[p][u] = {};
      if (!t[p][u][c]) t[p][u][c] = [];
      t[p][u][c].push(obj);
    }

    // Ensure current phase/update exists even if empty
    const p = phase.toUpperCase();
    const u = update.toUpperCase();
    if (!t[p]) t[p] = {};
    if (!t[p][u]) t[p][u] = {};
    for (const c of allCategoryIds) {
      if (!t[p][u][c]) t[p][u][c] = [];
    }

    return t;
  }, [objects, phase, update, allCategoryIds]);

  const toggle = (id: string) => {
    setExpanded(prev => ({ ...prev, [id]: !prev[id] }));
  };

  const openUploadToCategory = (categoryId: string) => {
    if (!isSessionUnlocked()) {
      const mode = getSecurityMode();
      const pass = window.prompt(
        mode === "individual"
          ? "Unlock required. Enter passphrase to upload evidence (session unlock)"
          : "Unlock required (organization mode). Enter passphrase to upload evidence"
      );
      if (!pass) return;
      unlockSession(defaultSessionDurationMs(mode));
    }
    setTargetCategory(categoryId);
    setIsImportOpen(true);
  };

  const handleAddCategory = () => {
    const name = newCategoryName.trim();
    if (!name) return;
    if (customCategories.includes(name)) return;
    saveCustomCategories([...customCategories, name]);
    setNewCategoryName("");
    setIsAddCategoryOpen(false);
  };

  const handlePhaseChange = async (next: string) => {
    const prev = phase;
    setPhase(next);
    setUpdate("UP01");
    if (addMilestone) {
      await addMilestone({
        title: `Phase change: ${prev} → ${next}`,
        outcome: `Case moved to ${next}. Update reset to UP01 for audit structuring.`,
        tags: ["case_phase"],
      });
    }
  };

  const handleUpdateChange = async (next: string) => {
    const prev = update;
    setUpdate(next);
    if (addMilestone) {
      await addMilestone({
        title: `Update change: ${phase}/${prev} → ${phase}/${next}`,
        outcome: `Case update incremented to ${next}. Evidence will be indexed under ${phase}/${next}.`,
        tags: ["case_update"],
      });
    }
  };

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      {/* Header */}
      <div className="flex items-center justify-between p-2 border-b border-border h-10 shrink-0">
        <span className="text-xs font-bold text-text-2 uppercase tracking-wider px-2">Evidence</span>
        <div className="flex items-center gap-1">
          <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => setIsAddCategoryOpen(true)} title="New Category">
            <FolderPlus className="size-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            className="h-6 w-6"
            onClick={() => {
              openUploadToCategory("documents");
            }}
            title={isSessionUnlocked() ? "Upload Evidence" : "Unlock required to upload evidence"}
          >
            <Upload className="size-3.5" />
          </Button>
        </div>
      </div>

      <div className="border-b border-border p-2 bg-surface-1">
        <div className="grid grid-cols-2 gap-2">
          <div className="space-y-1">
            <div className="text-[10px] text-text-3 px-1">Phase</div>
            <div className="flex items-center gap-1">
              <Select value={phase} onValueChange={(v) => void handlePhaseChange(v)}>
                <SelectTrigger className="h-7 text-xs bg-surface-2 border-transparent">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {Array.from({ length: 20 }).map((_, i) => {
                    const p = `P${String(i + 1).padStart(2, "0")}`;
                    return <SelectItem key={p} value={p}>{p}</SelectItem>;
                  })}
                </SelectContent>
              </Select>
              <Button
                variant="ghost"
                size="icon"
                className="h-7 w-7"
                onClick={() => void handlePhaseChange(createNextPhase())}
                title="Next Phase"
              >
                <ArrowRight className="size-4" />
              </Button>
            </div>
          </div>

          <div className="space-y-1">
            <div className="text-[10px] text-text-3 px-1">Update</div>
            <div className="flex items-center gap-1">
              <Select value={update} onValueChange={(v) => void handleUpdateChange(v)}>
                <SelectTrigger className="h-7 text-xs bg-surface-2 border-transparent">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {Array.from({ length: 50 }).map((_, i) => {
                    const u = `UP${String(i + 1).padStart(2, "0")}`;
                    return <SelectItem key={u} value={u}>{u}</SelectItem>;
                  })}
                </SelectContent>
              </Select>
              <Button
                variant="ghost"
                size="icon"
                className="h-7 w-7"
                onClick={() => void handleUpdateChange(createNextUpdate())}
                title="Next Update"
              >
                <GitBranch className="size-4" />
              </Button>
            </div>
          </div>
        </div>
        <div className="text-[10px] text-text-3 mt-2 px-1">
          Active root: <span className="font-mono">{phase}/{update}</span>
        </div>
      </div>

      <ScrollArea className="flex-1">
        <div className="p-2 space-y-1">
          {/* Evidence Root */}
          <div className="space-y-1">
            <div 
              className="flex items-center gap-1.5 px-2 py-1.5 hover:bg-surface-2 rounded-sm cursor-pointer select-none text-sm text-text font-medium"
              onClick={() => toggle("evidence")}
            >
              {expanded["evidence"] ? <ChevronDown className="size-3.5 text-text-3" /> : <ChevronRight className="size-3.5 text-text-3" />}
              {expanded["evidence"] ? <FolderOpen className="size-4 text-action" /> : <Folder className="size-4 text-action" />}
              <span>Case Evidence</span>
              <span className="text-xs text-text-3 ml-auto font-normal">{objects.length} files</span>
            </div>

            {expanded["evidence"] && (
              <div className="ml-3 space-y-1">
                {isLoadingObjects ? (
                  <div className="flex items-center justify-center py-4">
                    <Loader2 className="size-4 animate-spin text-text-3" />
                  </div>
                ) : (
                  Object.entries(tree)
                    .sort(([a], [b]) => a.localeCompare(b))
                    .map(([p, updates]) => (
                      <PhaseNode
                        key={p}
                        phase={p}
                        updates={updates}
                        expanded={expanded}
                        onToggle={toggle}
                        selectedObjectId={selectedObjectId}
                        onSelectObject={setSelectedObjectId}
                        onUploadToCategory={openUploadToCategory}
                      />
                    ))
                )}
              </div>
            )}
          </div>

          {/* Exports Folder */}
          <div className="space-y-1 mt-2 pt-2 border-t border-border">
            <div 
              className="flex items-center gap-1.5 px-2 py-1.5 hover:bg-surface-2 rounded-sm cursor-pointer select-none text-sm text-text"
              onClick={() => toggle("exports")}
            >
              {expanded["exports"] ? <ChevronDown className="size-3.5 text-text-3" /> : <ChevronRight className="size-3.5 text-text-3" />}
              <Package className="size-4 text-warn" />
              <span className="font-medium">Exports</span>
              <span className="text-xs text-text-3 ml-auto">{caseExports.length}</span>
            </div>
            {expanded["exports"] && (
              <div className="ml-6 space-y-1">
                {caseExports.length === 0 ? (
                  <div className="text-xs text-text-3 italic px-2 py-1">No exports yet</div>
                ) : (
                  caseExports.map((exp) => (
                    <div key={exp.export_id} className="text-xs px-2 py-1.5 hover:bg-surface-2 rounded-sm cursor-pointer flex items-center gap-2">
                      <Package className="size-3.5 text-warn" />
                      <span className="font-medium">{exp.profile}</span>
                      <span className="text-text-3 ml-auto">{new Date(exp.generated_at).toLocaleDateString()}</span>
                    </div>
                  ))
                )}
              </div>
            )}
          </div>
        </div>
      </ScrollArea>

      {/* File Import Dialog */}
      <FileImportDialog 
        isOpen={isImportOpen} 
        onClose={() => { setIsImportOpen(false); setTargetCategory(null); }} 
        targetFolder={targetCategory}
      />

      {/* Add Category Dialog */}
      <Dialog open={isAddCategoryOpen} onOpenChange={setIsAddCategoryOpen}>
        <DialogContent className="sm:max-w-[350px]">
          <DialogHeader>
            <DialogTitle>Create Category</DialogTitle>
            <DialogDescription>
              Add a custom category under {phase}/{update} (e.g. warrants, lab, interviews).
            </DialogDescription>
          </DialogHeader>
          <div className="py-4">
            <Input
              placeholder="Category name..."
              value={newCategoryName}
              onChange={(e) => setNewCategoryName(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && handleAddCategory()}
            />
          </div>
          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsAddCategoryOpen(false)}>Cancel</Button>
            <Button onClick={handleAddCategory} disabled={!newCategoryName.trim()}>Create</Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

function getCategoryDef(categoryId: string) {
  const found = CATEGORY_DEFS.find((c) => c.id === categoryId);
  return (
    found || {
      id: categoryId,
      name: categoryId,
      icon: Folder,
      color: "text-text-2",
    }
  );
}

function PhaseNode({
  phase,
  updates,
  expanded,
  onToggle,
  selectedObjectId,
  onSelectObject,
  onUploadToCategory,
}: {
  phase: string;
  updates: Record<string, Record<string, any[]>>;
  expanded: Record<string, boolean>;
  onToggle: (id: string) => void;
  selectedObjectId: string | null;
  onSelectObject: (id: string) => void;
  onUploadToCategory: (categoryId: string) => void;
}) {
  const phaseKey = `phase:${phase}`;
  const isOpen = expanded[phaseKey] ?? true;

  return (
    <div className="space-y-1">
      <div
        className="flex items-center gap-1.5 px-2 py-1 hover:bg-surface-2 rounded-sm cursor-pointer select-none text-sm"
        onClick={() => onToggle(phaseKey)}
      >
        {isOpen ? <ChevronDown className="size-3.5 text-text-3" /> : <ChevronRight className="size-3.5 text-text-3" />}
        <FolderOpen className="size-4 text-action" />
        <span className="font-medium">{phase}</span>
      </div>

      {isOpen && (
        <div className="ml-4 space-y-1 border-l border-border pl-2">
          {Object.entries(updates)
            .sort(([a], [b]) => a.localeCompare(b))
            .map(([u, categories]) => (
              <UpdateNode
                key={`${phase}/${u}`}
                phase={phase}
                update={u}
                categories={categories}
                expanded={expanded}
                onToggle={onToggle}
                selectedObjectId={selectedObjectId}
                onSelectObject={onSelectObject}
                onUploadToCategory={onUploadToCategory}
              />
            ))}
        </div>
      )}
    </div>
  );
}

function UpdateNode({
  phase,
  update,
  categories,
  expanded,
  onToggle,
  selectedObjectId,
  onSelectObject,
  onUploadToCategory,
}: {
  phase: string;
  update: string;
  categories: Record<string, any[]>;
  expanded: Record<string, boolean>;
  onToggle: (id: string) => void;
  selectedObjectId: string | null;
  onSelectObject: (id: string) => void;
  onUploadToCategory: (categoryId: string) => void;
}) {
  const updateKey = `update:${phase}/${update}`;
  const isOpen = expanded[updateKey] ?? true;
  const total = Object.values(categories).reduce((acc, arr) => acc + arr.length, 0);

  return (
    <div className="space-y-0.5">
      <div
        className="flex items-center gap-1.5 px-2 py-1 hover:bg-surface-2 rounded-sm cursor-pointer select-none text-sm"
        onClick={() => onToggle(updateKey)}
      >
        {isOpen ? <ChevronDown className="size-3 text-text-3" /> : <ChevronRight className="size-3 text-text-3" />}
        <GitBranch className="size-4 text-text-2" />
        <span className="font-medium">{update}</span>
        <span className="text-xs text-text-3 ml-auto">{total}</span>
      </div>

      {isOpen && (
        <div className="ml-4 space-y-0.5 border-l border-border pl-2">
          {Object.entries(categories)
            .sort(([a], [b]) => a.localeCompare(b))
            .map(([categoryId, objs]) => (
              <CategoryNode
                key={`${phase}/${update}/${categoryId}`}
                categoryId={categoryId}
                objects={objs}
                expanded={expanded}
                onToggle={onToggle}
                selectedObjectId={selectedObjectId}
                onSelectObject={onSelectObject}
                onUpload={() => onUploadToCategory(categoryId)}
              />
            ))}
        </div>
      )}
    </div>
  );
}

function CategoryNode({
  categoryId,
  objects,
  expanded,
  onToggle,
  selectedObjectId,
  onSelectObject,
  onUpload,
}: {
  categoryId: string;
  objects: Array<{
    object_id: string;
    canonical_name: string;
    mime_type: string;
    byte_size: number;
    content_hash: string;
  }>;
  expanded: Record<string, boolean>;
  onToggle: (id: string) => void;
  selectedObjectId: string | null;
  onSelectObject: (id: string) => void;
  onUpload: () => void;
}) {
  const def = getCategoryDef(categoryId);
  const Icon = def.icon;
  const catKey = `cat:${categoryId}`;
  const isOpen = expanded[catKey] ?? true;
  const canUpload = isSessionUnlocked();

  return (
    <div className="space-y-0.5">
      <div className="flex items-center group">
        <div
          className="flex-1 flex items-center gap-1.5 px-2 py-1 hover:bg-surface-2 rounded-sm cursor-pointer select-none text-sm"
          onClick={() => onToggle(catKey)}
        >
          {isOpen ? <ChevronDown className="size-3 text-text-3" /> : <ChevronRight className="size-3 text-text-3" />}
          <Icon className={cn("size-4", def.color)} />
          <span>{def.name}</span>
          <span className="text-xs text-text-3 ml-auto">{objects.length}</span>
        </div>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" className="h-6 w-6 opacity-0 group-hover:opacity-100">
              <MoreHorizontal className="size-3.5" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem
              onClick={canUpload ? onUpload : undefined}
              disabled={!canUpload}
              title={!canUpload ? "Unlock required to upload evidence" : undefined}
            >
              <Upload className="mr-2 size-4" />
              Upload to category
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>

      {isOpen && (
        <div className="ml-5 space-y-0.5 border-l border-border pl-2">
          {objects.length === 0 ? (
            <div
              className={cn(
                "text-xs italic px-2 py-1",
                canUpload
                  ? "text-text-3 cursor-pointer hover:text-action"
                  : "text-text-3/60 cursor-not-allowed"
              )}
              title={canUpload ? "Upload evidence" : "Unlock required to upload evidence"}
              onClick={canUpload ? onUpload : undefined}
            >
              + Add files...
            </div>
          ) : (
            objects.map((obj) => (
              <div key={obj.object_id} onClick={() => onSelectObject(obj.object_id)}>
                <EvidenceCard
                  name={obj.canonical_name}
                  type={getEvidenceType(obj.mime_type)}
                  size={formatBytes(obj.byte_size)}
                  hash={obj.content_hash.slice(0, 4) + "..." + obj.content_hash.slice(-4)}
                  selected={selectedObjectId === obj.object_id}
                />
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
