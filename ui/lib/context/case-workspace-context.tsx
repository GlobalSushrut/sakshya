"use client";

import * as React from "react";
import { useCaseEvents } from "@/lib/hooks/use-events";
import { useCaseObjects, useUploadObject } from "@/lib/hooks/use-objects";
import { useCaseVersions, useFinalizeVersion } from "@/lib/hooks/use-versions";
import { useCaseExports, useGenerateExport } from "@/lib/hooks/use-exports";
import { useAddNote, useAddMilestone, useAddCommunication } from "@/lib/hooks/use-records";
import type {
  Event,
  EvidenceObject,
  Version,
  Export,
  AddNoteRequest,
  AddMilestoneRequest,
  AddCommunicationRequest,
  FinalizeVersionRequest,
  GenerateExportRequest,
} from "@/lib/api/types";

// ─────────────────────────────────────────────────────────────────────────────
// Context Types
// ─────────────────────────────────────────────────────────────────────────────

interface CaseWorkspaceContextValue {
  // Case ID
  caseId: string;

  // Case structuring (Phase / Update)
  phase: string;
  update: string;
  setPhase: (phase: string) => void;
  setUpdate: (update: string) => void;
  createNextPhase: () => string;
  createNextUpdate: () => string;

  // Selection state
  selectedObjectId: string | null;
  selectedEventId: string | null;
  setSelectedObjectId: (id: string | null) => void;
  setSelectedEventId: (id: string | null) => void;

  // Data
  events: Event[];
  objects: EvidenceObject[];
  versions: Version[];
  exports: Export[];

  // Loading states
  isLoadingEvents: boolean;
  isLoadingObjects: boolean;
  isLoadingVersions: boolean;
  isLoadingExports: boolean;

  // Error states
  eventsError: Error | undefined;
  objectsError: Error | undefined;
  versionsError: Error | undefined;
  exportsError: Error | undefined;

  // Derived data
  selectedObject: EvidenceObject | undefined;
  selectedEvent: Event | undefined;

  // Mutations
  uploadFile: ((args: { file: File; canonicalName?: string; folderPath?: string; occurredAt?: string }) => Promise<unknown>) | undefined;
  isUploading: boolean;

  addNote: ((args: AddNoteRequest) => Promise<unknown>) | undefined;
  addMilestone: ((args: AddMilestoneRequest) => Promise<unknown>) | undefined;
  addCommunication: ((args: AddCommunicationRequest) => Promise<unknown>) | undefined;
  isAddingRecord: boolean;

  finalizeVersion: ((args: FinalizeVersionRequest) => Promise<unknown>) | undefined;
  isFinalizing: boolean;

  generateExport: ((args: GenerateExportRequest) => Promise<unknown>) | undefined;
  isGenerating: boolean;

  // Refresh functions
  refreshEvents: () => void;
  refreshObjects: () => void;
  refreshVersions: () => void;
  refreshExports: () => void;
  refreshAll: () => void;
}

const CaseWorkspaceContext = React.createContext<CaseWorkspaceContextValue | null>(null);

// ─────────────────────────────────────────────────────────────────────────────
// Provider
// ─────────────────────────────────────────────────────────────────────────────

interface CaseWorkspaceProviderProps {
  caseId: string;
  children: React.ReactNode;
}

export function CaseWorkspaceProvider({ caseId, children }: CaseWorkspaceProviderProps) {
  // Phase / Update state (persisted locally per case)
  const phaseStorageKey = React.useMemo(() => `case:${caseId}:phase`, [caseId]);
  const updateStorageKey = React.useMemo(() => `case:${caseId}:update`, [caseId]);

  const [phase, setPhaseState] = React.useState("P01");
  const [update, setUpdateState] = React.useState("UP01");

  React.useEffect(() => {
    try {
      const storedPhase = localStorage.getItem(phaseStorageKey);
      const storedUpdate = localStorage.getItem(updateStorageKey);
      if (storedPhase) setPhaseState(storedPhase);
      if (storedUpdate) setUpdateState(storedUpdate);
    } catch {
      // ignore
    }
  }, [phaseStorageKey, updateStorageKey]);

  const setPhase = React.useCallback(
    (p: string) => {
      setPhaseState(p);
      try {
        localStorage.setItem(phaseStorageKey, p);
      } catch {
        // ignore
      }
    },
    [phaseStorageKey]
  );

  const setUpdate = React.useCallback(
    (u: string) => {
      setUpdateState(u);
      try {
        localStorage.setItem(updateStorageKey, u);
      } catch {
        // ignore
      }
    },
    [updateStorageKey]
  );

  const createNextPhase = React.useCallback(() => {
    const current = phase.match(/^P(\d+)$/i);
    const nextNum = current ? Number(current[1]) + 1 : 1;
    const next = `P${String(nextNum).padStart(2, "0")}`;
    setPhase(next);
    setUpdate("UP01");
    return next;
  }, [phase, setPhase, setUpdate]);

  const createNextUpdate = React.useCallback(() => {
    const current = update.match(/^UP(\d+)$/i);
    const nextNum = current ? Number(current[1]) + 1 : 1;
    const next = `UP${String(nextNum).padStart(2, "0")}`;
    setUpdate(next);
    return next;
  }, [update, setUpdate]);

  // Selection state
  const [selectedObjectId, setSelectedObjectId] = React.useState<string | null>(null);
  const [selectedEventId, setSelectedEventId] = React.useState<string | null>(null);

  // Data hooks
  const {
    events,
    isLoading: isLoadingEvents,
    error: eventsError,
    mutate: refreshEvents,
  } = useCaseEvents(caseId);

  const {
    objects,
    isLoading: isLoadingObjects,
    error: objectsError,
    mutate: refreshObjects,
  } = useCaseObjects(caseId);

  const {
    versions,
    isLoading: isLoadingVersions,
    error: versionsError,
    mutate: refreshVersions,
  } = useCaseVersions(caseId);

  const {
    exports,
    isLoading: isLoadingExports,
    error: exportsError,
    mutate: refreshExports,
  } = useCaseExports(caseId);

  // Mutation hooks
  const { uploadObject: uploadFile, isUploading } = useUploadObject(caseId);
  const { addNote, isAdding: isAddingNote } = useAddNote(caseId);
  const { addMilestone, isAdding: isAddingMilestone } = useAddMilestone(caseId);
  const { addCommunication, isAdding: isAddingCommunication } = useAddCommunication(caseId);
  const { finalizeVersion, isFinalizing } = useFinalizeVersion(caseId);
  const { generateExport, isGenerating } = useGenerateExport(caseId);

  // Derived data
  const selectedObject = React.useMemo(
    () => objects.find((o) => o.object_id === selectedObjectId),
    [objects, selectedObjectId]
  );

  const selectedEvent = React.useMemo(
    () => events.find((e) => e.id === selectedEventId),
    [events, selectedEventId]
  );

  // Refresh all data
  const refreshAll = React.useCallback(() => {
    refreshEvents();
    refreshObjects();
    refreshVersions();
    refreshExports();
  }, [refreshEvents, refreshObjects, refreshVersions, refreshExports]);

  // Auto-refresh after mutations
  const wrappedUploadFile = React.useCallback(
    async (args: { file: File; canonicalName?: string; folderPath?: string; occurredAt?: string }) => {
      if (!uploadFile) return;
      const result = await uploadFile(args);
      refreshObjects();
      refreshEvents();
      return result;
    },
    [uploadFile, refreshObjects, refreshEvents]
  );

  const wrappedAddNote = React.useCallback(
    async (args: AddNoteRequest) => {
      if (!addNote) return;
      const result = await addNote(args);
      refreshEvents();
      return result;
    },
    [addNote, refreshEvents]
  );

  const wrappedAddMilestone = React.useCallback(
    async (args: AddMilestoneRequest) => {
      if (!addMilestone) return;
      const result = await addMilestone(args);
      refreshEvents();
      return result;
    },
    [addMilestone, refreshEvents]
  );

  const wrappedAddCommunication = React.useCallback(
    async (args: AddCommunicationRequest) => {
      if (!addCommunication) return;
      const result = await addCommunication(args);
      refreshEvents();
      return result;
    },
    [addCommunication, refreshEvents]
  );

  const wrappedFinalizeVersion = React.useCallback(
    async (args: FinalizeVersionRequest) => {
      if (!finalizeVersion) return;
      const result = await finalizeVersion(args);
      refreshVersions();
      refreshEvents();
      return result;
    },
    [finalizeVersion, refreshVersions, refreshEvents]
  );

  const wrappedGenerateExport = React.useCallback(
    async (args: GenerateExportRequest) => {
      if (!generateExport) return;
      const result = await generateExport(args);
      refreshExports();
      refreshEvents();
      return result;
    },
    [generateExport, refreshExports, refreshEvents]
  );

  const value: CaseWorkspaceContextValue = {
    caseId,
    phase,
    update,
    setPhase,
    setUpdate,
    createNextPhase,
    createNextUpdate,
    selectedObjectId,
    selectedEventId,
    setSelectedObjectId,
    setSelectedEventId,
    events,
    objects,
    versions,
    exports,
    isLoadingEvents,
    isLoadingObjects,
    isLoadingVersions,
    isLoadingExports,
    eventsError,
    objectsError,
    versionsError,
    exportsError,
    selectedObject,
    selectedEvent,
    uploadFile: uploadFile ? wrappedUploadFile : undefined,
    isUploading,
    addNote: addNote ? wrappedAddNote : undefined,
    addMilestone: addMilestone ? wrappedAddMilestone : undefined,
    addCommunication: addCommunication ? wrappedAddCommunication : undefined,
    isAddingRecord: isAddingNote || isAddingMilestone || isAddingCommunication,
    finalizeVersion: finalizeVersion ? wrappedFinalizeVersion : undefined,
    isFinalizing,
    generateExport: generateExport ? wrappedGenerateExport : undefined,
    isGenerating,
    refreshEvents,
    refreshObjects,
    refreshVersions,
    refreshExports,
    refreshAll,
  };

  return (
    <CaseWorkspaceContext.Provider value={value}>
      {children}
    </CaseWorkspaceContext.Provider>
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// Hook
// ─────────────────────────────────────────────────────────────────────────────

export function useCaseWorkspace() {
  const context = React.useContext(CaseWorkspaceContext);
  if (!context) {
    throw new Error("useCaseWorkspace must be used within a CaseWorkspaceProvider");
  }
  return context;
}
