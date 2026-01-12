"use client";

import * as React from "react";
import { useRouter } from "next/navigation";
import { Command } from "cmdk";
import { 
  Calculator, 
  Calendar, 
  CreditCard, 
  Settings, 
  Smile, 
  User,
  Search,
  FileText,
  Briefcase,
  Plus
} from "lucide-react";
import { cn } from "@/lib/utils";

export function CommandPalette() {
  const router = useRouter();
  const [open, setOpen] = React.useState(false);

  React.useEffect(() => {
    const down = (e: KeyboardEvent) => {
      if (e.key === "k" && (e.metaKey || e.ctrlKey)) {
        e.preventDefault();
        setOpen((open) => !open);
      }
    };

    document.addEventListener("keydown", down);
    return () => document.removeEventListener("keydown", down);
  }, []);

  return (
    <Command.Dialog
      open={open}
      onOpenChange={setOpen}
      label="Global Command Menu"
      className="fixed top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-full max-w-[640px] bg-surface-1 rounded-lg shadow-2xl border border-border overflow-hidden z-50 p-0"
    >
      <div className="flex items-center border-b border-border px-3" cmdk-input-wrapper="">
        <Search className="mr-2 h-4 w-4 shrink-0 opacity-50" />
        <Command.Input 
          placeholder="Type a command or search..." 
          className="flex h-11 w-full rounded-md bg-transparent py-3 text-sm outline-none placeholder:text-text-3 disabled:cursor-not-allowed disabled:opacity-50 text-text"
        />
      </div>
      
      <Command.List className="max-h-[300px] overflow-y-auto overflow-x-hidden p-1">
        <Command.Empty className="py-6 text-center text-sm text-text-2">
          No results found.
        </Command.Empty>

        <Command.Group heading="Suggestions" className="text-xs font-medium text-text-2 px-2 py-1.5 [&_[cmdk-group-heading]]:px-2 [&_[cmdk-group-heading]]:pb-1.5 [&_[cmdk-group-heading]]:text-text-3">
          <Command.Item 
            onSelect={() => { setOpen(false); router.push("/cases/102"); }}
            className="relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm outline-none aria-selected:bg-surface-2 aria-selected:text-text data-[disabled]:pointer-events-none data-[disabled]:opacity-50 text-text"
          >
            <Briefcase className="mr-2 h-4 w-4" />
            <span>Go to Current Case</span>
          </Command.Item>
          <Command.Item 
            onSelect={() => { setOpen(false); router.push("/cases/new"); }}
            className="relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm outline-none aria-selected:bg-surface-2 aria-selected:text-text data-[disabled]:pointer-events-none data-[disabled]:opacity-50 text-text"
          >
            <Plus className="mr-2 h-4 w-4" />
            <span>New Case...</span>
          </Command.Item>
          <Command.Item 
            onSelect={() => { setOpen(false); }}
            className="relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm outline-none aria-selected:bg-surface-2 aria-selected:text-text data-[disabled]:pointer-events-none data-[disabled]:opacity-50 text-text"
          >
            <FileText className="mr-2 h-4 w-4" />
            <span>Search Evidence...</span>
          </Command.Item>
        </Command.Group>

        <Command.Separator className="my-1 h-px bg-border" />

        <Command.Group heading="System" className="text-xs font-medium text-text-2 px-2 py-1.5 [&_[cmdk-group-heading]]:px-2 [&_[cmdk-group-heading]]:pb-1.5 [&_[cmdk-group-heading]]:text-text-3">
          <Command.Item 
             onSelect={() => { setOpen(false); router.push("/settings"); }}
             className="relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm outline-none aria-selected:bg-surface-2 aria-selected:text-text data-[disabled]:pointer-events-none data-[disabled]:opacity-50 text-text"
          >
            <Settings className="mr-2 h-4 w-4" />
            <span>Settings</span>
          </Command.Item>
          <Command.Item 
            className="relative flex cursor-default select-none items-center rounded-sm px-2 py-1.5 text-sm outline-none aria-selected:bg-surface-2 aria-selected:text-text data-[disabled]:pointer-events-none data-[disabled]:opacity-50 text-text"
          >
            <User className="mr-2 h-4 w-4" />
            <span>Switch Operator...</span>
          </Command.Item>
        </Command.Group>
      </Command.List>

      <div className="border-t border-border p-2 flex items-center justify-between text-[10px] text-text-3 bg-surface-2">
        <div className="flex gap-2">
          <span><strong>↑↓</strong> to navigate</span>
          <span><strong>↵</strong> to select</span>
        </div>
        <span><strong>esc</strong> to close</span>
      </div>
    </Command.Dialog>
  );
}
