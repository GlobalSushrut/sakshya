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
  Bell,
  Calendar,
  Clock,
  AlertCircle,
  CheckCircle2,
  Circle,
  Flag,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface RemindersPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

interface Reminder {
  id: string;
  title: string;
  description: string;
  dueDate: string | null;
  priority: "low" | "medium" | "high";
  completed: boolean;
  createdAt: string;
}

const PRIORITY_COLORS = {
  low: "text-text-3",
  medium: "text-warn",
  high: "text-red-400",
};

function formatDueDate(dateStr: string | null): string {
  if (!dateStr) return "No due date";
  const date = new Date(dateStr);
  const now = new Date();
  const diffMs = date.getTime() - now.getTime();
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffDays < 0) return `Overdue by ${Math.abs(diffDays)}d`;
  if (diffDays === 0) return "Due today";
  if (diffDays === 1) return "Due tomorrow";
  if (diffDays < 7) return `Due in ${diffDays}d`;
  return date.toLocaleDateString();
}

export function RemindersPanel({ className, ...props }: RemindersPanelProps) {
  const { caseId } = useCaseWorkspace();
  
  // Local state for reminders (stored in localStorage for now)
  // In a real implementation, this would be backed by the backend
  const [reminders, setReminders] = React.useState<Reminder[]>([]);
  const [isAddOpen, setIsAddOpen] = React.useState(false);
  const [newTitle, setNewTitle] = React.useState("");
  const [newDescription, setNewDescription] = React.useState("");
  const [newDueDate, setNewDueDate] = React.useState("");
  const [newPriority, setNewPriority] = React.useState<"low" | "medium" | "high">("medium");
  const [filter, setFilter] = React.useState<"all" | "pending" | "completed">("pending");

  // Load reminders from localStorage on mount
  React.useEffect(() => {
    const stored = localStorage.getItem(`reminders:${caseId}`);
    if (stored) {
      try {
        setReminders(JSON.parse(stored));
      } catch {
        setReminders([]);
      }
    }
  }, [caseId]);

  // Save reminders to localStorage
  const saveReminders = (newReminders: Reminder[]) => {
    setReminders(newReminders);
    localStorage.setItem(`reminders:${caseId}`, JSON.stringify(newReminders));
  };

  const handleAddReminder = () => {
    if (!newTitle.trim()) return;

    const newReminder: Reminder = {
      id: `rem_${Date.now()}`,
      title: newTitle.trim(),
      description: newDescription.trim(),
      dueDate: newDueDate || null,
      priority: newPriority,
      completed: false,
      createdAt: new Date().toISOString(),
    };

    saveReminders([newReminder, ...reminders]);
    setNewTitle("");
    setNewDescription("");
    setNewDueDate("");
    setNewPriority("medium");
    setIsAddOpen(false);
  };

  const toggleComplete = (id: string) => {
    saveReminders(
      reminders.map((r) =>
        r.id === id ? { ...r, completed: !r.completed } : r
      )
    );
  };

  const deleteReminder = (id: string) => {
    saveReminders(reminders.filter((r) => r.id !== id));
  };

  // Filter reminders
  const filteredReminders = React.useMemo(() => {
    return reminders.filter((r) => {
      if (filter === "pending") return !r.completed;
      if (filter === "completed") return r.completed;
      return true;
    });
  }, [reminders, filter]);

  // Sort: overdue first, then by due date, then by priority
  const sortedReminders = React.useMemo(() => {
    return [...filteredReminders].sort((a, b) => {
      // Completed items at the bottom
      if (a.completed !== b.completed) return a.completed ? 1 : -1;
      
      // Overdue items first
      const now = Date.now();
      const aOverdue = a.dueDate && new Date(a.dueDate).getTime() < now;
      const bOverdue = b.dueDate && new Date(b.dueDate).getTime() < now;
      if (aOverdue !== bOverdue) return aOverdue ? -1 : 1;

      // By due date
      if (a.dueDate && b.dueDate) {
        return new Date(a.dueDate).getTime() - new Date(b.dueDate).getTime();
      }
      if (a.dueDate) return -1;
      if (b.dueDate) return 1;

      // By priority
      const priorityOrder = { high: 0, medium: 1, low: 2 };
      return priorityOrder[a.priority] - priorityOrder[b.priority];
    });
  }, [filteredReminders]);

  const pendingCount = reminders.filter((r) => !r.completed).length;
  const overdueCount = reminders.filter(
    (r) => !r.completed && r.dueDate && new Date(r.dueDate).getTime() < Date.now()
  ).length;

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      {/* Header */}
      <div className="flex items-center justify-between p-2 border-b border-border h-10 shrink-0">
        <div className="flex items-center gap-2 px-2">
          <span className="text-xs font-bold text-text-2 uppercase tracking-wider">Tasks</span>
          {pendingCount > 0 && (
            <span className="text-[10px] bg-action/20 text-action px-1.5 py-0.5 rounded-full">
              {pendingCount}
            </span>
          )}
          {overdueCount > 0 && (
            <span className="text-[10px] bg-red-500/20 text-red-400 px-1.5 py-0.5 rounded-full">
              {overdueCount} overdue
            </span>
          )}
        </div>
        <Button
          variant="ghost"
          size="icon"
          className="h-6 w-6"
          onClick={() => setIsAddOpen(true)}
          title="Add Task"
        >
          <Plus className="size-3.5" />
        </Button>
      </div>

      {/* Filter Tabs */}
      <div className="flex items-center gap-1 p-2 border-b border-border">
        <Button
          variant={filter === "pending" ? "default" : "ghost"}
          size="sm"
          className="h-6 text-xs"
          onClick={() => setFilter("pending")}
        >
          Pending
        </Button>
        <Button
          variant={filter === "completed" ? "default" : "ghost"}
          size="sm"
          className="h-6 text-xs"
          onClick={() => setFilter("completed")}
        >
          Completed
        </Button>
        <Button
          variant={filter === "all" ? "default" : "ghost"}
          size="sm"
          className="h-6 text-xs"
          onClick={() => setFilter("all")}
        >
          All
        </Button>
      </div>

      {/* Reminders List */}
      <ScrollArea className="flex-1">
        <div className="p-2 space-y-2">
          {sortedReminders.length === 0 ? (
            <div className="flex flex-col items-center justify-center py-8 text-text-3">
              <Bell className="size-8 mb-2 opacity-50" />
              <span className="text-xs">
                {filter === "completed"
                  ? "No completed tasks"
                  : filter === "pending"
                  ? "No pending tasks"
                  : "No tasks yet"}
              </span>
              {filter !== "completed" && (
                <Button
                  variant="link"
                  size="sm"
                  className="text-xs mt-1 h-auto p-0"
                  onClick={() => setIsAddOpen(true)}
                >
                  Add a task
                </Button>
              )}
            </div>
          ) : (
            sortedReminders.map((reminder) => (
              <ReminderCard
                key={reminder.id}
                reminder={reminder}
                onToggle={() => toggleComplete(reminder.id)}
                onDelete={() => deleteReminder(reminder.id)}
              />
            ))
          )}
        </div>
      </ScrollArea>

      {/* Add Reminder Dialog */}
      <Dialog open={isAddOpen} onOpenChange={setIsAddOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Add Task</DialogTitle>
            <DialogDescription>
              Create a new task or reminder for this case.
            </DialogDescription>
          </DialogHeader>

          <div className="space-y-4 py-4">
            <div className="space-y-2">
              <Label htmlFor="task-title">Title</Label>
              <Input
                id="task-title"
                placeholder="Task title..."
                value={newTitle}
                onChange={(e) => setNewTitle(e.target.value)}
              />
            </div>

            <div className="space-y-2">
              <Label htmlFor="task-description">Description (optional)</Label>
              <Textarea
                id="task-description"
                placeholder="Additional details..."
                value={newDescription}
                onChange={(e) => setNewDescription(e.target.value)}
                className="min-h-[80px]"
              />
            </div>

            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <Label htmlFor="task-due">Due Date</Label>
                <Input
                  id="task-due"
                  type="date"
                  value={newDueDate}
                  onChange={(e) => setNewDueDate(e.target.value)}
                />
              </div>

              <div className="space-y-2">
                <Label>Priority</Label>
                <Select value={newPriority} onValueChange={(v) => setNewPriority(v as "low" | "medium" | "high")}>
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="low">Low</SelectItem>
                    <SelectItem value="medium">Medium</SelectItem>
                    <SelectItem value="high">High</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            </div>
          </div>

          <DialogFooter>
            <Button variant="ghost" onClick={() => setIsAddOpen(false)}>
              Cancel
            </Button>
            <Button onClick={handleAddReminder} disabled={!newTitle.trim()}>
              Add Task
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}

// Reminder card component
function ReminderCard({
  reminder,
  onToggle,
  onDelete,
}: {
  reminder: Reminder;
  onToggle: () => void;
  onDelete: () => void;
}) {
  const isOverdue = !reminder.completed && reminder.dueDate && new Date(reminder.dueDate).getTime() < Date.now();

  return (
    <div
      className={cn(
        "p-3 border rounded-sm transition-colors",
        reminder.completed
          ? "border-border bg-surface-2 opacity-60"
          : isOverdue
          ? "border-red-500/30 bg-red-500/5"
          : "border-border bg-surface-2 hover:bg-bg"
      )}
    >
      <div className="flex items-start gap-3">
        <button
          onClick={onToggle}
          className="mt-0.5 shrink-0"
        >
          {reminder.completed ? (
            <CheckCircle2 className="size-4 text-green-400" />
          ) : (
            <Circle className="size-4 text-text-3 hover:text-action" />
          )}
        </button>

        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 mb-1">
            <span
              className={cn(
                "font-medium text-sm",
                reminder.completed ? "text-text-3 line-through" : "text-text"
              )}
            >
              {reminder.title}
            </span>
            <Flag className={cn("size-3", PRIORITY_COLORS[reminder.priority])} />
          </div>

          {reminder.description && (
            <p className="text-xs text-text-3 line-clamp-2 mb-1">{reminder.description}</p>
          )}

          <div className="flex items-center gap-3 text-[10px]">
            {reminder.dueDate && (
              <span
                className={cn(
                  "flex items-center gap-1",
                  isOverdue ? "text-red-400" : "text-text-3"
                )}
              >
                <Calendar className="size-3" />
                {formatDueDate(reminder.dueDate)}
              </span>
            )}
            <button
              onClick={onDelete}
              className="text-text-3 hover:text-red-400 transition-colors"
            >
              Delete
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
