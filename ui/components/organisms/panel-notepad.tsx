"use client"

import * as React from "react";
import { cn } from "@/lib/utils";
import { Button } from "@/components/atoms/button";
import {
  Bold,
  Italic,
  Underline,
  Link as LinkIcon,
  List,
  ListOrdered,
  Heading1,
  Heading2,
  Save,
  Paperclip,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";
import { getObjectDownloadUrl } from "@/lib/api/client";

interface NotepadPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function NotepadPanel({ className, ...props }: NotepadPanelProps) {
  const { caseId, selectedObject } = useCaseWorkspace();
  const storageKey = React.useMemo(() => `case:${caseId}:notepad_html`, [caseId]);
  const editorRef = React.useRef<HTMLDivElement | null>(null);
  const [content, setContent] = React.useState<string>("");
  const [isSaving, setIsSaving] = React.useState(false);

  const selectedDownloadUrl = React.useMemo(() => {
    if (!selectedObject) return null;
    return getObjectDownloadUrl(caseId, selectedObject.object_id);
  }, [caseId, selectedObject]);

  React.useEffect(() => {
    try {
      const stored = localStorage.getItem(storageKey);
      if (stored) setContent(stored);
    } catch {
      // ignore
    }
  }, [storageKey]);

  React.useEffect(() => {
    const timer = setTimeout(() => {
      try {
        setIsSaving(true);
        localStorage.setItem(storageKey, content);
      } catch {
        // ignore
      } finally {
        setTimeout(() => setIsSaving(false), 400);
      }
    }, 800);

    return () => clearTimeout(timer);
  }, [content, storageKey]);

  const exec = (command: string, value?: string) => {
    editorRef.current?.focus();
    document.execCommand(command, false, value);
    setContent(editorRef.current?.innerHTML || "");
  };

  const insertLink = () => {
    const url = window.prompt("Enter link URL");
    if (!url) return;
    exec("createLink", url);
  };

  const insertSelectedEvidence = () => {
    if (!selectedObject || !selectedDownloadUrl) {
      window.alert("Select an evidence item from the file tree first.");
      return;
    }

    const safeName = selectedObject.canonical_name.replace(/</g, "&lt;").replace(/>/g, "&gt;");
    const safeHash = selectedObject.content_hash.replace(/</g, "&lt;").replace(/>/g, "&gt;");
    const isImage = selectedObject.mime_type?.startsWith("image/");

    const html = isImage
      ? `<figure style="margin: 12px 0; padding: 10px; border: 1px solid #e5e7eb; border-radius: 8px; background: #fff;">
           <img src="${selectedDownloadUrl}" alt="${safeName}" style="max-width: 100%; height: auto; border-radius: 6px;" />
           <figcaption style="margin-top: 8px; font-size: 12px; color: #374151;">
             <div><strong>Evidence:</strong> ${safeName}</div>
             <div style="font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Liberation Mono', 'Courier New', monospace; color: #6b7280;">hash: ${safeHash}</div>
           </figcaption>
         </figure>`
      : `<p style="margin: 10px 0;">
           <strong>Evidence:</strong> <a href="${selectedDownloadUrl}" target="_blank" rel="noopener noreferrer">${safeName}</a>
           <br/>
           <span style="font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Liberation Mono', 'Courier New', monospace; color: #6b7280; font-size: 12px;">hash: ${safeHash}</span>
         </p>`;

    exec("insertHTML", html);
  };

  const manualSave = () => {
    try {
      setIsSaving(true);
      localStorage.setItem(storageKey, editorRef.current?.innerHTML || content);
    } catch {
      // ignore
    } finally {
      setTimeout(() => setIsSaving(false), 400);
    }
  };

  return (
    <div className={cn("flex flex-col h-full bg-surface-1 border-l border-border", className)} {...props}>
      <div className="flex items-center justify-between p-2 border-b border-border h-10 shrink-0">
        <span className="text-xs font-bold text-text-2 uppercase tracking-wider px-2">Notepad</span>
        <div className="flex items-center gap-1">
          {isSaving ? (
            <span className="text-[10px] text-text-3 animate-pulse mr-2">Saving...</span>
          ) : (
            <span className="text-[10px] text-text-3 mr-2">Saved locally</span>
          )}
        </div>
      </div>

      {/* Toolbar */}
      <div className="flex items-center gap-1 p-1 border-b border-border bg-surface-2">
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => exec("bold")}>
          <Bold className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => exec("italic")}>
          <Italic className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => exec("underline")}>
          <Underline className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => exec("insertUnorderedList")}>
          <List className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => exec("insertOrderedList")}>
          <ListOrdered className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => exec("formatBlock", "h1")}>
          <Heading1 className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => exec("formatBlock", "h2")}>
          <Heading2 className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={insertLink}>
          <LinkIcon className="size-3.5" />
        </Button>
        <Button
          variant="ghost"
          size="icon"
          className="h-6 w-6"
          onClick={insertSelectedEvidence}
          title={selectedObject ? `Insert ${selectedObject.canonical_name}` : "Insert selected evidence"}
        >
          <Paperclip className="size-3.5" />
        </Button>
        <div className="flex-1" />
        <Button variant="ghost" size="icon" className="h-6 w-6" onClick={manualSave}>
          <Save className="size-3.5" />
        </Button>
      </div>

      <div className="flex-1 relative">
        <div
          ref={editorRef}
          className="absolute inset-0 w-full h-full overflow-auto rounded-none border-0 bg-surface-1 p-3 text-sm focus:outline-none"
          contentEditable
          suppressContentEditableWarning
          onInput={() => setContent(editorRef.current?.innerHTML || "")}
          dangerouslySetInnerHTML={{ __html: content || "<p class='text-gray-400'>Start writing your case report...</p>" }}
        />
      </div>
    </div>
  );
}
