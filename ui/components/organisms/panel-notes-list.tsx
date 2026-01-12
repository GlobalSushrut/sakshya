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
  Plus,
  Search,
  StickyNote,
  Loader2,
  AlertCircle,
  Clock,
  User,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface NotesListPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

interface NoteItem {
  id: string;
  title: string;
  body: string;
  recorded_at: string;
  recorded_by: string;
}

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
  return date.toLocaleDateString();
}

export function NotesListPanel({ className, ...props }: NotesListPanelProps) {
  const { events, isLoadingEvents, addNote, isAddingRecord, refreshEvents } = useCaseWorkspace();
  
  const [searchQuery, setSearchQuery] = React.useState("");
  const [isAddOpen, setIsAddOpen] = React.useState(false);
  const [newTitle, setNewTitle] = React.useState("");
  const [newBody, setNewBody] = React.useState("");
  const [addError, setAddError] = React.useState<string | null>(null);
  const [selectedNote, setSelectedNote] = React.useState<NoteItem | null>(null);

  // Extract notes from events
  const notes: NoteItem[] = React.useMemo(() => {
    return events
      .filter((e) => e.event_type === "NoteAdded")
      .map((e) => ({
        id: e.id,
        title: (e.payload as { title?: string })?.title || "Untitled Note",
        body: (e.payload as { body?: string })?.body || "",
        recorded_at: e.recorded_at,
        recorded_by: e.recorded_by,
      }))
      .sort((a, b) => new Date(b.recorded_at).getTime() - new Date(a.recorded_at).getTime());
  }, [events]);

  // Filter notes by search
  const filteredNotes = React.useMemo(() => {
    if (!searchQuery) return notes;
    const query = searchQuery.toLowerCase();
    return notes.filter(
      (n) =>
        n.title.toLowerCase().includes(query) ||
        n.body.toLowerCase().includes(query)
    );
  }, [notes, searchQuery]);

  const handleAddNote = async () => {
    if (!addNote || !newTitle.trim()) return;
    setAddError(null);

    try {
      await addNote({ title: newTitle.trim(), body: newBody.trim() });
      setNewTitle("");
      setNewBody("");
      setIsAddOpen(false);
      refreshEvents();
    } catch (err) {
      setAddError(err instanceof Error ? err.message : "Failed to add note");
    }
  };

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      {/* Header */}
      <div className="flex items-center justify-between p-2 border-b border-border h-10 shrink-0">
        <span className="text-xs font-bold text-text-2 uppercase tracking-wider px-2">Notes</span>
        <Button
          variant="ghost"
          size="icon"
          className="h-6 w-6"
          onClick={() => setIsAddOpen(true)}
          title="Add Note"
        >
          <Plus className="size-3.5" />
        </Button>
      </div>

      {/* Search */}
      <div className="p-2 border-b border-border">
        <div className="relative">
          <Search className="absolute left-2 top-1/2 size-3.5 -translate-y-1/2 text-text-3" />
          <Input
            placeholder="Search notes..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="h-7 pl-7 text-xs bg-surface-2 border-transparent"
          />
        </div>
      </div>

      {/* Notes List */}
      <ScrollArea className="flex-1">
        <div className="p-2 space-y-2">
          {isLoadingEvents ? (
            <div className="flex items-center justify-center py-8">
              <Loader2 className="size-5 animate-spin text-text-3" />
            </div>
          ) : filteredNotes.length === 0 ? (
            <div className="flex flex-col items-center justify-center py-8 text-text-3">
              <StickyNote className="size-8 mb-2 opacity-50" />
              <span className="text-xs">
                {notes.length === 0 ? "No notes yet" : "No notes match your search"}
              </span>
              {notes.length === 0 && (
                <Button
                  variant="link"
                  size="sm"
                  className="text-xs mt-1 h-auto p-0"
                  onClick={() => setIsAddOpen(true)}
                >
                  Add your first note
                </Button>
              )}
            </div>
          ) : (
            filteredNotes.map((note) => (
              <NoteCard
                key={note.id}
                note={note}
                onClick={() => setSelectedNote(note)}
              />
            ))
          )}
        </div>
      </ScrollArea>

      {/* Add Note Dialog */}
      <Dialog open={isAddOpen} onOpenChange={setIsAddOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Add Note</DialogTitle>
            <DialogDescription>
              Add a new note to this case. Notes are recorded in the audit trail.
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label htmlFor="note-title">Title</Label>
              <Input
                id="note-title"
                placeholder="Note title..."
                value={newTitle}
                onChange={(e) => setNewTitle(e.target.value)}
              />
            </div>

            <div className="space-y-2">
              <Label htmlFor="note-body">Content</Label>
              <Textarea
                id="note-body"
                placeholder="Write your note here..."
                value={newBody}
                onChange={(e) => setNewBody(e.target.value)}
                className="min-h-[150px]"
              />
            </div>

            {addError && (
              <div className="flex items-center gap-2 rounded-sm border border-red-500/30 bg-red-500/10 p-3 text-sm text-red-400">
                <AlertCircle className="size-4 shrink-0" />
                <span>{addError}</span>
              </div>
            )}
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsAddOpen(false)} disabled={isAddingRecord}>
              Cancel
            </Button>
            <Button onClick={handleAddNote} disabled={isAddingRecord || !newTitle.trim()}>
              {isAddingRecord ? "Adding..." : "Add Note"}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* View Note Dialog */}
      <Dialog open={!!selectedNote} onOpenChange={(open) => !open && setSelectedNote(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{selectedNote?.title}</DialogTitle>
            <DialogDescription>
              <div className="flex items-center gap-4 mt-1">
                <span className="flex items-center gap-1">
                  <Clock className="size-3" />
                  {selectedNote && formatRelativeTime(selectedNote.recorded_at)}
                </span>
                <span className="flex items-center gap-1">
                  <User className="size-3" />
                  {selectedNote?.recorded_by.slice(0, 12)}...
                </span>
              </div>
            </DialogDescription>
          </DialogHeader>

          <div className="py-4">
            <div className="bg-surface-2 rounded-sm p-4 text-sm text-text whitespace-pre-wrap">
              {selectedNote?.body || <span className="text-text-3 italic">No content</span>}
            </div>
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setSelectedNote(null)}>
              Close
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

// Note card component
function NoteCard({ note, onClick }: { note: NoteItem; onClick: () => void }) {
  return (
    <div
      className="p-3 border border-border rounded-sm bg-surface-2 hover:bg-bg cursor-pointer transition-colors"
      onClick={onClick}
    >
      <div className="flex items-start justify-between gap-2 mb-1">
        <span className="font-medium text-sm text-text line-clamp-1">{note.title}</span>
        <span className="text-[10px] text-text-3 shrink-0">{formatRelativeTime(note.recorded_at)}</span>
      </div>
      {note.body && (
        <p className="text-xs text-text-2 line-clamp-2">{note.body}</p>
      )}
    </div>
  );
}
