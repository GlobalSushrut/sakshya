"use client";

import * as React from "react";
import { MainLayout } from "@/components/shell/main-layout";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Badge } from "@/components/atoms/badge";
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
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/atoms/dialog";
import { Label } from "@/components/atoms/label";
import {
  Plus,
  Search,
  MoreHorizontal,
  Pencil,
  Archive,
  CheckCircle,
  FolderOpen,
  Loader2,
  AlertCircle,
  Briefcase,
} from "lucide-react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useCases, useUpdateCase } from "@/lib/hooks/use-cases";
import type { Case } from "@/lib/api/types";

// Status options for filtering and editing
const STATUS_OPTIONS = [
  { value: "all", label: "All Statuses" },
  { value: "open", label: "Open" },
  { value: "closed", label: "Closed" },
  { value: "archived", label: "Archived" },
];

const CATEGORY_LABELS: Record<string, string> = {
  criminal: "Criminal Investigation",
  fraud: "Fraud Investigation",
  incident: "Incident Response",
  security_incident: "Security Incident",
  litigation: "Civil Litigation",
  audit: "Internal Audit",
  tax_preparation: "Tax Preparation",
  patient_safety: "Patient Safety",
  clinical_trial: "Clinical Trial",
  hr: "HR Investigation",
  dispute: "Dispute Resolution",
  compliance: "Compliance Review",
  other: "Other",
};

function formatRelativeTime(dateStr: string): string {
  const date = new Date(dateStr);
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffMins < 1) return "just now";
  if (diffMins < 60) return `${diffMins}m ago`;
  if (diffHours < 24) return `${diffHours}h ago`;
  if (diffDays < 7) return `${diffDays}d ago`;
  if (diffDays < 30) return `${Math.floor(diffDays / 7)}w ago`;
  return date.toLocaleDateString();
}

function getStatusBadgeVariant(status: string): "default" | "pending" | "verified" | "outline" {
  switch (status.toLowerCase()) {
    case "open":
      return "pending";
    case "closed":
      return "verified";
    case "archived":
      return "outline";
    default:
      return "default";
  }
}

export default function AllCasesPage() {
  const router = useRouter();
  const { cases, isLoading, isError, mutate } = useCases();
  
  // Filters
  const [searchQuery, setSearchQuery] = React.useState("");
  const [statusFilter, setStatusFilter] = React.useState("all");
  
  // Edit dialog state
  const [editingCase, setEditingCase] = React.useState<Case | null>(null);
  const [editTitle, setEditTitle] = React.useState("");
  const [editStatus, setEditStatus] = React.useState("");
  const [editError, setEditError] = React.useState<string | null>(null);

  // Filter cases
  const filteredCases = React.useMemo(() => {
    return cases.filter((c) => {
      // Status filter
      if (statusFilter !== "all" && c.status.toLowerCase() !== statusFilter) {
        return false;
      }
      // Search filter (title or case_id)
      if (searchQuery) {
        const query = searchQuery.toLowerCase();
        return (
          c.title.toLowerCase().includes(query) ||
          c.case_id.toLowerCase().includes(query) ||
          c.category.toLowerCase().includes(query)
        );
      }
      return true;
    });
  }, [cases, statusFilter, searchQuery]);

  // Open edit dialog
  const openEditDialog = (caseItem: Case) => {
    setEditingCase(caseItem);
    setEditTitle(caseItem.title);
    setEditStatus(caseItem.status.toLowerCase());
    setEditError(null);
  };

  // Close edit dialog
  const closeEditDialog = () => {
    setEditingCase(null);
    setEditTitle("");
    setEditStatus("");
    setEditError(null);
  };

  return (
    <MainLayout>
      <div className="flex h-full flex-col bg-bg">
        {/* Header */}
        <div className="flex items-center justify-between border-b border-border bg-surface-1 p-4">
          <div>
            <h1 className="text-lg font-semibold text-text">All Cases</h1>
            <p className="text-xs text-text-2">
              {filteredCases.length} case{filteredCases.length !== 1 ? "s" : ""} found
            </p>
          </div>
          <Link href="/cases/new">
            <Button>
              <Plus className="mr-2 size-4" />
              New Case
            </Button>
          </Link>
        </div>

        {/* Filters */}
        <div className="flex items-center gap-4 border-b border-border bg-surface-1 px-4 py-3">
          <div className="relative flex-1 max-w-md">
            <Search className="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-text-3" />
            <Input
              placeholder="Search by title, ID, or category..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="pl-9"
            />
          </div>
          <Select value={statusFilter} onValueChange={setStatusFilter}>
            <SelectTrigger className="w-40">
              <SelectValue placeholder="Status" />
            </SelectTrigger>
            <SelectContent>
              {STATUS_OPTIONS.map((opt) => (
                <SelectItem key={opt.value} value={opt.value}>
                  {opt.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        {/* Cases List */}
        <div className="flex-1 overflow-y-auto p-4">
          {isLoading ? (
            <div className="flex items-center justify-center h-32">
              <Loader2 className="size-6 animate-spin text-text-3" />
            </div>
          ) : isError ? (
            <div className="flex flex-col items-center justify-center h-32 text-text-3">
              <AlertCircle className="size-6 mb-2" />
              <span className="text-sm">Failed to load cases</span>
              <span className="text-xs mt-1">Is the kernel-api running?</span>
            </div>
          ) : filteredCases.length === 0 ? (
            <div className="flex flex-col items-center justify-center h-32 text-text-3">
              <Briefcase className="size-8 mb-2 opacity-50" />
              <span className="text-sm">
                {cases.length === 0 ? "No cases yet" : "No cases match your filters"}
              </span>
              {cases.length === 0 && (
                <Link href="/cases/new" className="text-action text-sm mt-1 hover:underline">
                  Create your first case
                </Link>
              )}
            </div>
          ) : (
            <div className="space-y-2">
              {filteredCases.map((c) => (
                <CaseListItem
                  key={c.case_id}
                  caseItem={c}
                  onEdit={() => openEditDialog(c)}
                  onOpen={() => router.push(`/cases/${c.case_id}`)}
                />
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Edit Case Dialog */}
      {editingCase && (
        <EditCaseDialog
          caseItem={editingCase}
          editTitle={editTitle}
          setEditTitle={setEditTitle}
          editStatus={editStatus}
          setEditStatus={setEditStatus}
          editError={editError}
          setEditError={setEditError}
          onClose={closeEditDialog}
          onSuccess={() => {
            mutate();
            closeEditDialog();
          }}
        />
      )}
    </MainLayout>
  );
}

// Case list item component
interface CaseListItemProps {
  caseItem: Case;
  onEdit: () => void;
  onOpen: () => void;
}

function CaseListItem({ caseItem, onEdit, onOpen }: CaseListItemProps) {
  return (
    <div className="flex items-center justify-between p-4 border border-border rounded-sm bg-surface-1 hover:bg-surface-2 transition-colors group">
      <div className="flex items-center gap-4 flex-1 min-w-0 cursor-pointer" onClick={onOpen}>
        <div className="size-10 rounded-full bg-surface-2 flex items-center justify-center text-text-2 shrink-0">
          <Briefcase className="size-5" />
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2">
            <span className="font-medium text-text truncate group-hover:text-action transition-colors">
              {caseItem.title}
            </span>
            <Badge variant={getStatusBadgeVariant(caseItem.status)} className="shrink-0">
              {caseItem.status}
            </Badge>
          </div>
          <div className="flex items-center gap-3 text-xs text-text-3 mt-1">
            <span className="font-mono">{caseItem.case_id.slice(0, 12)}...</span>
            <span>•</span>
            <span>{CATEGORY_LABELS[caseItem.category] || caseItem.category}</span>
            <span>•</span>
            <span>{formatRelativeTime(caseItem.created_at)}</span>
          </div>
        </div>
      </div>
      
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="icon" className="shrink-0">
            <MoreHorizontal className="size-4" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem onClick={onOpen}>
            <FolderOpen className="mr-2 size-4" />
            Open Case
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onEdit}>
            <Pencil className="mr-2 size-4" />
            Edit Details
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem onClick={onEdit}>
            <CheckCircle className="mr-2 size-4" />
            Mark as Closed
          </DropdownMenuItem>
          <DropdownMenuItem onClick={onEdit}>
            <Archive className="mr-2 size-4" />
            Archive
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}

// Edit case dialog component
interface EditCaseDialogProps {
  caseItem: Case;
  editTitle: string;
  setEditTitle: (v: string) => void;
  editStatus: string;
  setEditStatus: (v: string) => void;
  editError: string | null;
  setEditError: (v: string | null) => void;
  onClose: () => void;
  onSuccess: () => void;
}

function EditCaseDialog({
  caseItem,
  editTitle,
  setEditTitle,
  editStatus,
  setEditStatus,
  editError,
  setEditError,
  onClose,
  onSuccess,
}: EditCaseDialogProps) {
  const { updateCase, isUpdating } = useUpdateCase(caseItem.case_id);

  const handleSave = async () => {
    setEditError(null);
    
    const updates: { title?: string; status?: string } = {};
    
    if (editTitle !== caseItem.title) {
      updates.title = editTitle;
    }
    if (editStatus !== caseItem.status.toLowerCase()) {
      updates.status = editStatus;
    }
    
    if (Object.keys(updates).length === 0) {
      onClose();
      return;
    }
    
    try {
      await updateCase(updates);
      onSuccess();
    } catch (err) {
      setEditError(err instanceof Error ? err.message : "Failed to update case");
    }
  };

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Edit Case</DialogTitle>
          <DialogDescription>
            Update case title or status. Changes are recorded in the audit trail.
          </DialogDescription>
        </DialogHeader>
        
        <div className="space-y-4 py-4">
          <div className="space-y-2">
            <Label htmlFor="edit-title">Case Title</Label>
            <Input
              id="edit-title"
              value={editTitle}
              onChange={(e) => setEditTitle(e.target.value)}
            />
          </div>
          
          <div className="space-y-2">
            <Label>Status</Label>
            <Select value={editStatus} onValueChange={setEditStatus}>
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="open">Open</SelectItem>
                <SelectItem value="closed">Closed</SelectItem>
                <SelectItem value="archived">Archived</SelectItem>
              </SelectContent>
            </Select>
          </div>
          
          {editError && (
            <div className="flex items-center gap-2 rounded-sm border border-red-500/30 bg-red-500/10 p-3 text-sm text-red-400">
              <AlertCircle className="size-4 shrink-0" />
              <span>{editError}</span>
            </div>
          )}
        </div>
        
        <DialogFooter>
          <Button variant="ghost" onClick={onClose} disabled={isUpdating}>
            Cancel
          </Button>
          <Button onClick={handleSave} disabled={isUpdating || !editTitle.trim()}>
            {isUpdating ? "Saving..." : "Save Changes"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
