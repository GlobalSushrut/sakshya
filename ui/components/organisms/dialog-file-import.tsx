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
import { Progress } from "@/components/atoms/progress";
import { Upload, File as FileIcon, X, ShieldCheck, AlertCircle } from "lucide-react";
import { cn } from "@/lib/utils";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";
import { recordEvidenceMetadata } from "@/lib/api/client";
import { defaultSessionDurationMs, getSecurityMode, isSessionUnlocked, unlockSession } from "@/lib/security";

interface FileImportDialogProps {
  isOpen: boolean;
  onClose: () => void;
  targetFolder?: string | null;
}

export function FileImportDialog({ isOpen, onClose, targetFolder }: FileImportDialogProps) {
  const { caseId, phase, update, uploadFile, isUploading, refreshEvents } = useCaseWorkspace();
  const [dragActive, setDragActive] = React.useState(false);

  type UploadItem = {
    id: string;
    file: File;
    canonicalName: string;
    occurredAtLocal: string;
    description: string;
    status: "pending" | "uploading" | "done" | "error";
    error?: string;
  };

  const [items, setItems] = React.useState<UploadItem[]>([]);
  const [folderPath, setFolderPath] = React.useState("");
  const [collectedBy, setCollectedBy] = React.useState("");
  const [collectionLocation, setCollectionLocation] = React.useState("");
  const [preservation, setPreservation] = React.useState("");
  const [descriptionTemplate, setDescriptionTemplate] = React.useState("");
  const [error, setError] = React.useState<string | null>(null);
  const [progress, setProgress] = React.useState(0);
  const [isBatchUploading, setIsBatchUploading] = React.useState(false);

  const busy = isUploading || isBatchUploading;

  const categoryId = targetFolder ?? "documents";

  const evidenceSeqKey = React.useMemo(
    () => `case:${caseId}:${phase}:${update}:evidence_seq`,
    [caseId, phase, update]
  );

  const nextEvidenceSeq = React.useCallback((): number => {
    try {
      const raw = localStorage.getItem(evidenceSeqKey);
      const current = raw ? Number(raw) : 0;
      const next = Number.isFinite(current) ? current + 1 : 1;
      localStorage.setItem(evidenceSeqKey, String(next));
      return next;
    } catch {
      return 1;
    }
  }, [evidenceSeqKey]);

  const inferCategoryFromMime = React.useCallback((mime: string): string => {
    if (mime.startsWith("image/")) return "photos";
    if (mime.startsWith("video/")) return "videos";
    if (mime.startsWith("audio/")) return "audio";
    if (mime.includes("pdf") || mime.includes("word") || mime.includes("document")) return "documents";
    if (mime.includes("text") || mime.includes("report")) return "reports";
    return "other";
  }, []);

  React.useEffect(() => {
    if (!isOpen) return;
    // targetFolder is treated as category id; build full audit folder_path
    const cat = targetFolder ?? "documents";
    setFolderPath(`${phase}/${update}/${cat}`);
  }, [isOpen, targetFolder]);

  const addFiles = React.useCallback(
    (files: FileList | File[]) => {
      const list = Array.isArray(files) ? files : Array.from(files);
      if (list.length === 0) return;

      setItems((prev) => {
        const next: UploadItem[] = [...prev];
        for (const f of list) {
          const id = `f_${f.name}_${f.lastModified}_${Math.random().toString(16).slice(2)}`;

          const cat = targetFolder ?? inferCategoryFromMime(f.type || "");
          const fp = folderPath || `${phase}/${update}/${cat}`;

          const seq = nextEvidenceSeq();
          const caseShort = caseId.replace(/-/g, "").slice(0, 8).toUpperCase();
          const safeFileName = f.name.replace(/\s+/g, "_");
          const canonical = `CASE-${caseShort}-${phase}-${update}-${String(seq).padStart(4, "0")}_${safeFileName}`;

          const dt = new Date(f.lastModified);
          const occurredLocal = new Date(dt.getTime() - dt.getTimezoneOffset() * 60000)
            .toISOString()
            .slice(0, 16);

          next.push({
            id,
            file: f,
            canonicalName: canonical,
            occurredAtLocal: occurredLocal,
            description: "",
            status: "pending",
          });

          // Ensure folder path is set when first files are added
          if (!folderPath) {
            setFolderPath(fp);
          }
        }
        return next;
      });
    },
    [caseId, folderPath, inferCategoryFromMime, nextEvidenceSeq, phase, targetFolder, update]
  );

  const handleDrag = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.type === "dragenter" || e.type === "dragover") {
      setDragActive(true);
    } else if (e.type === "dragleave") {
      setDragActive(false);
    }
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragActive(false);
    if (!isSessionUnlocked()) {
      setError("Session locked. Unlock required before adding evidence.");
      return;
    }
    if (e.dataTransfer.files && e.dataTransfer.files.length > 0) {
      setError(null);
      addFiles(e.dataTransfer.files);
    }
  };

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    e.preventDefault();
    if (!isSessionUnlocked()) {
      setError("Session locked. Unlock required before adding evidence.");
      return;
    }
    if (e.target.files && e.target.files.length > 0) {
      setError(null);
      addFiles(e.target.files);
      e.target.value = "";
    }
  };

  const updateItem = React.useCallback((id: string, patch: Partial<UploadItem>) => {
    setItems((prev) => prev.map((it) => (it.id === id ? { ...it, ...patch } : it)));
  }, []);

  const removeItem = React.useCallback((id: string) => {
    setItems((prev) => prev.filter((it) => it.id !== id));
  }, []);

  const applyTemplateToAllEmpty = React.useCallback(() => {
    const tpl = descriptionTemplate.trim();
    if (!tpl) return;
    setItems((prev) =>
      prev.map((it) => (it.description.trim() ? it : { ...it, description: tpl }))
    );
  }, [descriptionTemplate]);

  const clearSuccessful = React.useCallback(() => {
    if (busy) return;
    setItems((prev) => prev.filter((it) => it.status !== "done"));
  }, [busy]);

  const runUpload = React.useCallback(
    async (list: UploadItem[]) => {
      if (!uploadFile) return;
      if (list.length === 0) return;

      const fp = folderPath || `${phase}/${update}/${categoryId}`;
      setIsBatchUploading(true);

      for (let i = 0; i < list.length; i++) {
        const current = list[i];
        updateItem(current.id, { status: "uploading", error: undefined });
        setProgress(Math.round((i / list.length) * 100));

        const occurredAt = current.occurredAtLocal
          ? new Date(current.occurredAtLocal).toISOString()
          : undefined;

        try {
          const result = (await uploadFile({
            file: current.file,
            canonicalName: current.canonicalName || undefined,
            folderPath: fp,
            occurredAt,
          })) as any;

          if (!result?.object_id) {
            throw new Error("Upload succeeded but did not return object_id");
          }

          await recordEvidenceMetadata(caseId, result.object_id, {
            canonical_name: current.canonicalName || current.file.name,
            folder_path: fp,
            occurred_at: occurredAt,
            collected_by: collectedBy.trim(),
            location: collectionLocation.trim(),
            preservation: preservation.trim(),
            description: (current.description || "").trim(),
          });

          updateItem(current.id, { status: "done" });
        } catch (e) {
          updateItem(current.id, {
            status: "error",
            error: e instanceof Error ? e.message : "Upload failed",
          });
        }
      }

      refreshEvents();
      setProgress(100);
      setIsBatchUploading(false);
    },
    [
      caseId,
      categoryId,
      collectedBy,
      collectionLocation,
      folderPath,
      phase,
      preservation,
      refreshEvents,
      update,
      updateItem,
      uploadFile,
    ]
  );

  const handleUpload = async () => {
    if (!uploadFile) return;
    if (items.length === 0) return;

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

    setError(null);
    setProgress(0);
    
    try {
      const snapshot = items;
      setItems((prev) => prev.map((it) => ({ ...it, status: "pending", error: undefined })));
      await runUpload(snapshot);

      const hasErrors = snapshot.some((it) => {
        const latest = items.find((x) => x.id === it.id);
        return (latest?.status || it.status) === "error";
      });

      if (!hasErrors) {
        setTimeout(() => {
          setItems([]);
          setFolderPath(`${phase}/${update}/${categoryId}`);
          setCollectedBy("");
          setCollectionLocation("");
          setPreservation("");
          setDescriptionTemplate("");
          setProgress(0);
          onClose();
        }, 400);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "Upload failed");
      setProgress(0);
      setIsBatchUploading(false);
    }
  };

  const retryFailed = React.useCallback(async () => {
    if (!uploadFile) return;
    const failed = items.filter((it) => it.status === "error");
    if (failed.length === 0) return;
    setItems((prev) =>
      prev.map((it) => (it.status === "error" ? { ...it, status: "pending", error: undefined } : it))
    );
    await runUpload(failed.map((it) => ({ ...it, status: "pending", error: undefined })));
  }, [items, runUpload, uploadFile]);

  const summary = React.useMemo(() => {
    const total = items.length;
    const done = items.filter((i) => i.status === "done").length;
    const failed = items.filter((i) => i.status === "error").length;
    const uploadingCount = items.filter((i) => i.status === "uploading").length;
    const pending = total - done - failed - uploadingCount;
    return { total, done, failed, pending, uploading: uploadingCount };
  }, [items]);

  const allRequiredOk = React.useMemo(() => {
    if (items.length === 0) return false;
    if (!folderPath.trim()) return false;
    if (!collectedBy.trim()) return false;
    if (!collectionLocation.trim()) return false;
    if (!preservation.trim()) return false;

    for (const it of items) {
      if (!it.canonicalName.trim()) return false;
      if (!it.occurredAtLocal) return false;
      if (!it.description.trim()) return false;
    }
    return true;
  }, [items, folderPath, collectedBy, collectionLocation, preservation]);

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className={items.length > 1 ? "sm:max-w-[720px]" : "sm:max-w-[425px]"}>
        <DialogHeader>
          <DialogTitle>Import Evidence</DialogTitle>
          <DialogDescription>
            Upload target:
            <span className="font-mono"> {folderPath || `${phase}/${update}/${categoryId}`}</span>
            {" — "}
            Complete the evidence register fields before upload.
          </DialogDescription>
        </DialogHeader>
        
        <div className="grid gap-4 py-4">
          {!isSessionUnlocked() && (
            <div className="rounded-lg border border-border bg-surface-2 p-3 text-xs text-text-2">
              <div className="font-medium text-text">Session Locked</div>
              <div className="mt-1">
                Unlock is required before uploading evidence to maintain strict chain-of-custody.
              </div>
              <div className="mt-2">
                <Button
                  size="sm"
                  variant="default"
                  onClick={() => {
                    const mode = getSecurityMode();
                    const pass = window.prompt(
                      mode === "individual"
                        ? "Enter passphrase to unlock signing for this session"
                        : "Enter passphrase to unlock signing (organization mode)"
                    );
                    if (!pass) return;
                    unlockSession(defaultSessionDurationMs(mode));
                  }}
                >
                  Unlock
                </Button>
              </div>
            </div>
          )}
          {/* Drop Zone */}
          {items.length === 0 ? (
            <div
              className={cn(
                "border-2 border-dashed rounded-lg p-8 flex flex-col items-center justify-center text-center cursor-pointer transition-colors",
                dragActive ? "border-action bg-action/5" : "border-border hover:bg-surface-2"
              )}
              onDragEnter={handleDrag}
              onDragLeave={handleDrag}
              onDragOver={handleDrag}
              onDrop={handleDrop}
              onClick={() => {
                if (!isSessionUnlocked()) return;
                document.getElementById("file-upload")?.click();
              }}
            >
              <input
                id="file-upload"
                type="file"
                multiple
                className="hidden"
                onChange={handleChange}
                disabled={!isSessionUnlocked()}
              />
              <div className="bg-surface-2 p-3 rounded-full mb-3">
                <Upload className="size-6 text-text-2" />
              </div>
              <p className="text-sm font-medium text-text">Click to upload or drag and drop</p>
              <p className="text-xs text-text-3 mt-1">
                Step 1: choose file.
                Step 2: fill strict evidence register.
                Step 3: upload (audit logged).
              </p>
            </div>
          ) : (
            <div className="space-y-4">
              <div className="grid gap-3">
                <div className="grid grid-cols-2 gap-4">
                  <div className="space-y-2">
                    <Label htmlFor="collected-by">Collected By</Label>
                    <Input
                      id="collected-by"
                      placeholder="Officer/Analyst name or ID"
                      value={collectedBy}
                      onChange={(e) => setCollectedBy(e.target.value)}
                      disabled={busy}
                    />
                  </div>
                  <div className="space-y-2">
                    <Label htmlFor="collection-location">Location</Label>
                    <Input
                      id="collection-location"
                      placeholder="Scene / lab / device / address"
                      value={collectionLocation}
                      onChange={(e) => setCollectionLocation(e.target.value)}
                      disabled={busy}
                    />
                  </div>

                </div>

                <div className="space-y-2">
                  <Label htmlFor="preservation">Preservation / Handling</Label>
                  <Input
                    id="preservation"
                    placeholder="e.g. sealed bag, write-blocked imaging, read-only export, tamper seal ID"
                    value={preservation}
                    onChange={(e) => setPreservation(e.target.value)}
                    disabled={busy}
                  />
                </div>

                <div className="space-y-2">
                  <Label htmlFor="folder-path">Folder (applies to all)</Label>
                  <Input
                    id="folder-path"
                    placeholder="e.g. documents / photos / lab / warrants"
                    value={folderPath}
                    onChange={(e) => setFolderPath(e.target.value)}
                    disabled={busy}
                  />
                </div>

                <div className="space-y-2">
                  <div className="flex items-center justify-between gap-2">
                    <Label htmlFor="desc-template">Description Template (optional)</Label>
                    <Button
                      type="button"
                      size="sm"
                      variant="outline"
                      className="h-7"
                      onClick={applyTemplateToAllEmpty}
                      disabled={busy || !descriptionTemplate.trim()}
                      title="Fill empty descriptions using this template"
                    >
                      Apply to empty
                    </Button>
                  </div>
                  <Textarea
                    id="desc-template"
                    value={descriptionTemplate}
                    onChange={(e) => setDescriptionTemplate(e.target.value)}
                    disabled={busy}
                    className="min-h-[60px]"
                    placeholder="Example: Collected during site visit. Device/scene context. Exhibit ref. Who handled it."
                  />
                </div>
              </div>

              <div className="space-y-2">
                <div className="text-xs text-text-2">
                  Files to import: <span className="font-mono">{items.length}</span>
                </div>
                <div className="grid gap-2">
                  {items.map((it) => (
                    <div key={it.id} className="border border-border rounded-lg bg-surface-2 p-3">
                      <div className="flex items-center gap-3">
                        <div className="bg-bg p-2 rounded border border-border shrink-0">
                          <FileIcon className="size-5 text-action" />
                        </div>
                        <div className="flex-1 min-w-0">
                          <div className="flex items-center justify-between gap-2">
                            <p className="text-sm font-medium truncate">{it.file.name}</p>
                            <div className="text-[10px] text-text-3 font-mono shrink-0">
                              {it.status === "uploading" && "uploading"}
                              {it.status === "done" && "done"}
                              {it.status === "error" && "error"}
                              {it.status === "pending" && "pending"}
                            </div>
                          </div>
                          <p className="text-xs text-text-3">{(it.file.size / 1024 / 1024).toFixed(2)} MB</p>
                        </div>
                        {!busy && (
                          <Button
                            variant="ghost"
                            size="icon"
                            className="h-6 w-6"
                            onClick={() => removeItem(it.id)}
                            title="Remove"
                          >
                            <X className="size-4" />
                          </Button>
                        )}
                      </div>

                      <div className="grid grid-cols-2 gap-3 mt-3">
                        <div className="space-y-1">
                          <Label className="text-[10px] text-text-3" htmlFor={`canonical-${it.id}`}>Evidence ID / Canonical Name</Label>
                          <Input
                            id={`canonical-${it.id}`}
                            value={it.canonicalName}
                            onChange={(e) => updateItem(it.id, { canonicalName: e.target.value })}
                            disabled={busy}
                          />
                        </div>
                        <div className="space-y-1">
                          <Label className="text-[10px] text-text-3" htmlFor={`occurred-${it.id}`}>Occurred At</Label>
                          <Input
                            id={`occurred-${it.id}`}
                            type="datetime-local"
                            value={it.occurredAtLocal}
                            onChange={(e) => updateItem(it.id, { occurredAtLocal: e.target.value })}
                            disabled={busy}
                          />
                        </div>
                      </div>

                      <div className="space-y-1 mt-3">
                        <div className="flex items-center justify-between gap-2">
                          <Label className="text-[10px] text-text-3" htmlFor={`desc-${it.id}`}>Evidence Description</Label>
                          <Button
                            type="button"
                            size="sm"
                            variant="ghost"
                            className="h-6 px-2 text-[10px]"
                            disabled={busy}
                            onClick={() => {
                              const idx = items.findIndex((x) => x.id === it.id);
                              if (idx <= 0) return;
                              const prev = items[idx - 1];
                              if (!prev?.description) return;
                              updateItem(it.id, { description: prev.description });
                            }}
                            title="Copy previous file description"
                          >
                            Copy prev
                          </Button>
                        </div>
                        <Textarea
                          id={`desc-${it.id}`}
                          value={it.description}
                          onChange={(e) => updateItem(it.id, { description: e.target.value })}
                          disabled={busy}
                          className="min-h-[70px]"
                        />
                      </div>

                      {it.status === "error" && it.error && (
                        <div className="mt-2 text-xs text-error">{it.error}</div>
                      )}
                    </div>
                  ))}
                </div>
              </div>

              {error && (
                <div className="flex items-center gap-2 text-xs text-error p-2 bg-error/10 rounded">
                  <AlertCircle className="size-4" />
                  <span>{error}</span>
                </div>
              )}

              {busy && (
                <div className="space-y-1.5">
                  <div className="flex justify-between text-xs">
                    <span className="text-text-2">Hashing & Uploading...</span>
                    <span className="font-mono">{progress}%</span>
                  </div>
                  <Progress value={progress} className="h-1.5" />
                  <div className="flex items-center gap-1.5 text-[10px] text-ok mt-1">
                    <ShieldCheck className="size-3" />
                    <span>Verifying integrity</span>
                  </div>
                </div>
              )}

              {items.length > 0 && (
                <div className="flex items-center justify-between gap-2 text-xs text-text-2">
                  <div className="font-mono">
                    total:{summary.total} / done:{summary.done} / failed:{summary.failed} / pending:{summary.pending}
                  </div>
                  <div className="flex gap-2">
                    <Button
                      type="button"
                      size="sm"
                      variant="outline"
                      className="h-7"
                      onClick={retryFailed}
                      disabled={busy || summary.failed === 0}
                    >
                      Retry failed
                    </Button>
                    <Button
                      type="button"
                      size="sm"
                      variant="ghost"
                      className="h-7"
                      onClick={clearSuccessful}
                      disabled={busy || summary.done === 0}
                      title="Remove successful files from the list"
                    >
                      Clear successful
                    </Button>
                  </div>
                </div>
              )}
            </div>
          )}
        </div>

        <DialogFooter>
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
          <Button
            onClick={handleUpload}
            disabled={
              !isSessionUnlocked() ||
              busy ||
              !uploadFile ||
              !folderPath.trim() ||
              !collectedBy.trim() ||
              !collectionLocation.trim() ||
              !preservation.trim() ||
              !allRequiredOk
            }
          >
            {busy ? "Processing..." : `Import ${items.length} File${items.length === 1 ? "" : "s"}`}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
