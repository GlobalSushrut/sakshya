/**
 * API Client for kernel-api
 * Handles fetch requests with error handling and type safety
 */

import type {
  Case,
  CreateCaseRequest,
  CreateCaseResult,
  UpdateCaseRequest,
  UpdateCaseResult,
  Event,
  EvidenceObject,
  AddObjectResult,
  AddNoteRequest,
  AddMilestoneRequest,
  AddCommunicationRequest,
  AddRecordResult,
  RecordEvidenceMetadataRequest,
  Version,
  FinalizeVersionRequest,
  FinalizeVersionResult,
  Export,
  GenerateExportRequest,
  GenerateExportResult,
  Release,
  LogReleaseRequest,
  LogReleaseResult,
  SystemStatus,
  ApiError,
  CustodyEvent,
  CreateCustodyEventRequest,
  LegalHold,
  CreateLegalHoldRequest,
  ReleaseLegalHoldRequest,
  Custodian,
  CreateCustodianRequest,
  EvidenceTag,
  CreateEvidenceTagRequest,
  IntegrityVerification,
} from "./types";

// ─────────────────────────────────────────────────────────────────────────────
// Configuration
// ─────────────────────────────────────────────────────────────────────────────

const KERNEL_API_URL = process.env.NEXT_PUBLIC_KERNEL_API_URL || "http://localhost:3006";

// ─────────────────────────────────────────────────────────────────────────────
// Error Handling
// ─────────────────────────────────────────────────────────────────────────────

export class ApiClientError extends Error {
  code: string;
  status: number;
  details?: Record<string, unknown>;

  constructor(message: string, code: string, status: number, details?: Record<string, unknown>) {
    super(message);
    this.name = "ApiClientError";
    this.code = code;
    this.status = status;
    this.details = details;
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// Base Fetch
// ─────────────────────────────────────────────────────────────────────────────

async function fetchJson<T>(
  path: string,
  options: RequestInit = {}
): Promise<T> {
  const url = `${KERNEL_API_URL}${path}`;
  
  const response = await fetch(url, {
    ...options,
    headers: {
      "Content-Type": "application/json",
      ...options.headers,
    },
  });

  if (!response.ok) {
    let errorData: ApiError;
    try {
      errorData = await response.json();
    } catch {
      errorData = {
        error: response.statusText || "Unknown error",
        code: "UNKNOWN",
      };
    }
    throw new ApiClientError(
      errorData.error,
      errorData.code,
      response.status,
      errorData.details
    );
  }

  // Handle 204 No Content
  if (response.status === 204) {
    return {} as T;
  }

  return response.json();
}

// ─────────────────────────────────────────────────────────────────────────────
// Cases
// ─────────────────────────────────────────────────────────────────────────────

export async function listCases(): Promise<Case[]> {
  const result = await fetchJson<{ cases: Case[] }>("/v1/cases");
  return result.cases;
}

export async function getCase(caseId: string): Promise<Case> {
  return fetchJson<Case>(`/v1/cases/${caseId}`);
}

export async function createCase(req: CreateCaseRequest): Promise<CreateCaseResult> {
  return fetchJson<CreateCaseResult>("/v1/cases", {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function updateCase(caseId: string, req: UpdateCaseRequest): Promise<UpdateCaseResult> {
  return fetchJson<UpdateCaseResult>(`/v1/cases/${caseId}`, {
    method: "PATCH",
    body: JSON.stringify(req),
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Events
// ─────────────────────────────────────────────────────────────────────────────

export async function getCaseEvents(caseId: string): Promise<Event[]> {
  const result = await fetchJson<{ events: Event[] }>(`/v1/cases/${caseId}/events`);
  return result.events;
}

// ─────────────────────────────────────────────────────────────────────────────
// Objects (Evidence)
// ─────────────────────────────────────────────────────────────────────────────

export async function getCaseObjects(caseId: string): Promise<EvidenceObject[]> {
  const result = await fetchJson<{ objects: EvidenceObject[] }>(`/v1/cases/${caseId}/objects`);
  return result.objects;
}

export async function getObject(caseId: string, objectId: string): Promise<EvidenceObject> {
  return fetchJson<EvidenceObject>(`/v1/cases/${caseId}/objects/${objectId}`);
}

export async function uploadObject(
  caseId: string,
  file: File,
  canonicalName?: string,
  folderPath?: string,
  occurredAt?: string
): Promise<AddObjectResult> {
  const formData = new FormData();
  formData.append("file", file);
  if (canonicalName) {
    formData.append("canonical_name", canonicalName);
  }
  if (folderPath) {
    formData.append("folder_path", folderPath);
  }
  if (occurredAt) {
    formData.append("occurred_at", occurredAt);
  }

  const url = `${KERNEL_API_URL}/v1/cases/${caseId}/objects`;
  const response = await fetch(url, {
    method: "POST",
    body: formData,
    // Don't set Content-Type header - browser will set it with boundary
  });

  if (!response.ok) {
    let errorData: ApiError;
    try {
      errorData = await response.json();
    } catch {
      errorData = {
        error: response.statusText || "Upload failed",
        code: "UPLOAD_ERROR",
      };
    }
    throw new ApiClientError(
      errorData.error,
      errorData.code,
      response.status,
      errorData.details
    );
  }

  return response.json();
}

export function getObjectDownloadUrl(_caseId: string, objectId: string): string {
  return `${KERNEL_API_URL}/v1/objects/${objectId}/download`;
}

// ─────────────────────────────────────────────────────────────────────────────
// Records (Notes, Milestones, Communications)
// ─────────────────────────────────────────────────────────────────────────────

export async function addNote(caseId: string, req: AddNoteRequest): Promise<AddRecordResult> {
  return fetchJson<AddRecordResult>(`/v1/cases/${caseId}/notes`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function addMilestone(caseId: string, req: AddMilestoneRequest): Promise<AddRecordResult> {
  return fetchJson<AddRecordResult>(`/v1/cases/${caseId}/milestones`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function addCommunication(caseId: string, req: AddCommunicationRequest): Promise<AddRecordResult> {
  return fetchJson<AddRecordResult>(`/v1/cases/${caseId}/communications`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function recordEvidenceMetadata(
  caseId: string,
  objectId: string,
  req: RecordEvidenceMetadataRequest
): Promise<AddRecordResult> {
  return fetchJson<AddRecordResult>(`/v1/cases/${caseId}/objects/${objectId}/metadata`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Versions
// ─────────────────────────────────────────────────────────────────────────────

export async function getCaseVersions(caseId: string): Promise<Version[]> {
  const result = await fetchJson<{ versions: Version[] }>(`/v1/cases/${caseId}/versions`);
  return result.versions;
}

export async function getVersion(caseId: string, versionId: string): Promise<Version> {
  return fetchJson<Version>(`/v1/cases/${caseId}/versions/${versionId}`);
}

export async function finalizeVersion(
  caseId: string,
  req: FinalizeVersionRequest
): Promise<FinalizeVersionResult> {
  return fetchJson<FinalizeVersionResult>(`/v1/cases/${caseId}/versions`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Exports
// ─────────────────────────────────────────────────────────────────────────────

export async function getCaseExports(caseId: string): Promise<Export[]> {
  const result = await fetchJson<{ exports: Export[] }>(`/v1/cases/${caseId}/exports`);
  return result.exports;
}

export async function getExport(caseId: string, exportId: string): Promise<Export> {
  return fetchJson<Export>(`/v1/cases/${caseId}/exports/${exportId}`);
}

export async function generateExport(
  caseId: string,
  req: GenerateExportRequest
): Promise<GenerateExportResult> {
  return fetchJson<GenerateExportResult>(`/v1/cases/${caseId}/exports`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Releases
// ─────────────────────────────────────────────────────────────────────────────

export async function getCaseReleases(caseId: string): Promise<Release[]> {
  const result = await fetchJson<{ releases: Release[] }>(`/v1/cases/${caseId}/releases`);
  return result.releases;
}

export async function logRelease(caseId: string, req: LogReleaseRequest): Promise<LogReleaseResult> {
  return fetchJson<LogReleaseResult>(`/v1/cases/${caseId}/releases`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// System
// ─────────────────────────────────────────────────────────────────────────────

export async function getSystemStatus(): Promise<SystemStatus> {
  return fetchJson<SystemStatus>("/v1/system");
}

// ─────────────────────────────────────────────────────────────────────────────
// Chain of Custody
// ─────────────────────────────────────────────────────────────────────────────

export async function getCustodyEvents(caseId: string, evidenceId?: string): Promise<CustodyEvent[]> {
  const path = evidenceId 
    ? `/v1/cases/${caseId}/custody?evidence_id=${evidenceId}`
    : `/v1/cases/${caseId}/custody`;
  const result = await fetchJson<{ custody_events: CustodyEvent[] }>(path);
  return result.custody_events;
}

export async function createCustodyEvent(
  caseId: string,
  req: CreateCustodyEventRequest
): Promise<{ custody_event_id: string; event_id: string }> {
  return fetchJson(`/v1/cases/${caseId}/custody`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Legal Holds
// ─────────────────────────────────────────────────────────────────────────────

export async function getLegalHolds(caseId: string): Promise<LegalHold[]> {
  const result = await fetchJson<{ legal_holds: LegalHold[] }>(`/v1/cases/${caseId}/holds`);
  return result.legal_holds;
}

export async function getLegalHold(caseId: string, holdId: string): Promise<LegalHold> {
  return fetchJson<LegalHold>(`/v1/cases/${caseId}/holds/${holdId}`);
}

export async function createLegalHold(
  caseId: string,
  req: CreateLegalHoldRequest
): Promise<{ hold_id: string; event_id: string }> {
  return fetchJson(`/v1/cases/${caseId}/holds`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function releaseLegalHold(
  caseId: string,
  holdId: string,
  req: ReleaseLegalHoldRequest
): Promise<{ event_id: string }> {
  return fetchJson(`/v1/cases/${caseId}/holds/${holdId}/release`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Custodians
// ─────────────────────────────────────────────────────────────────────────────

export async function getCustodians(caseId: string, holdId?: string): Promise<Custodian[]> {
  const path = holdId 
    ? `/v1/cases/${caseId}/custodians?hold_id=${holdId}`
    : `/v1/cases/${caseId}/custodians`;
  const result = await fetchJson<{ custodians: Custodian[] }>(path);
  return result.custodians;
}

export async function createCustodian(
  caseId: string,
  req: CreateCustodianRequest
): Promise<{ custodian_id: string; event_id: string }> {
  return fetchJson(`/v1/cases/${caseId}/custodians`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function acknowledgeCustodian(
  caseId: string,
  custodianId: string
): Promise<{ event_id: string }> {
  return fetchJson(`/v1/cases/${caseId}/custodians/${custodianId}/acknowledge`, {
    method: "POST",
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Evidence Tags
// ─────────────────────────────────────────────────────────────────────────────

export async function getEvidenceTags(caseId: string, evidenceId?: string): Promise<EvidenceTag[]> {
  const path = evidenceId 
    ? `/v1/cases/${caseId}/tags?evidence_id=${evidenceId}`
    : `/v1/cases/${caseId}/tags`;
  const result = await fetchJson<{ tags: EvidenceTag[] }>(path);
  return result.tags;
}

export async function createEvidenceTag(
  caseId: string,
  req: CreateEvidenceTagRequest
): Promise<{ tag_id: string; event_id: string }> {
  return fetchJson(`/v1/cases/${caseId}/tags`, {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function deleteEvidenceTag(
  caseId: string,
  tagId: string
): Promise<{ event_id: string }> {
  return fetchJson(`/v1/cases/${caseId}/tags/${tagId}`, {
    method: "DELETE",
  });
}

// ─────────────────────────────────────────────────────────────────────────────
// Integrity Verification
// ─────────────────────────────────────────────────────────────────────────────

export async function getIntegrityVerifications(
  caseId: string,
  evidenceId?: string
): Promise<IntegrityVerification[]> {
  const path = evidenceId 
    ? `/v1/cases/${caseId}/verifications?evidence_id=${evidenceId}`
    : `/v1/cases/${caseId}/verifications`;
  const result = await fetchJson<{ verifications: IntegrityVerification[] }>(path);
  return result.verifications;
}

export async function verifyEvidence(
  caseId: string,
  evidenceId: string
): Promise<IntegrityVerification> {
  return fetchJson(`/v1/cases/${caseId}/objects/${evidenceId}/verify`, {
    method: "POST",
  });
}

export async function verifyCaseIntegrity(
  caseId: string
): Promise<{ is_valid: boolean; event_count: number; chain_head_hash: string }> {
  return fetchJson(`/v1/cases/${caseId}/verify`, {
    method: "POST",
  });
}
