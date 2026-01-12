/**
 * Shared API types matching kernel-api responses
 * These mirror the Rust structs in services/kernel-api/src/handlers/*
 */

// ─────────────────────────────────────────────────────────────────────────────
// Case
// ─────────────────────────────────────────────────────────────────────────────

export interface Case {
  case_id: string;
  tenant_id: string;
  title: string;
  category: string;
  status: string;
  created_at: string; // RFC3339
  created_by: string;
  created_device_id: string;
}

export type CaseStatus = "Open" | "Closed" | "Archived";

export interface CreateCaseRequest {
  title: string;
  category: string;
}

export interface UpdateCaseRequest {
  title?: string;
  status?: string;
}

export interface UpdateCaseResult {
  case_id: string;
  event_id: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Event
// ─────────────────────────────────────────────────────────────────────────────

export interface Event {
  id: string;
  case_id: string;
  event_type: string;
  payload: Record<string, unknown>;
  recorded_at: string; // RFC3339
  recorded_by: string;
  recorded_device: string;
  prev_hash: string;
  event_hash: string;
  chain_head_hash: string;
  signature: string | null;
}

// ─────────────────────────────────────────────────────────────────────────────
// Object (Evidence)
// ─────────────────────────────────────────────────────────────────────────────

export interface EvidenceObject {
  object_id: string;
  canonical_name: string;
  content_hash: string;
  mime_type: string;
  byte_size: number;
  folder_path?: string | null;
  occurred_at?: string | null;
  source_event_id: string;
  recorded_at: string; // RFC3339
  recorded_by: string;
  recorded_device: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Version
// ─────────────────────────────────────────────────────────────────────────────

export interface Version {
  version_id: string;
  case_id: string;
  label: string;
  description: string;
  snapshot_hash: string;
  event_count: number;
  object_count: number;
  finalized_at: string; // RFC3339
  finalized_by: string;
}

export interface FinalizeVersionRequest {
  label: string;
  description: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Export
// ─────────────────────────────────────────────────────────────────────────────

export interface Export {
  export_id: string;
  case_id: string;
  version_id: string | null;
  profile: string;
  output_path: string;
  manifest_hash: string;
  generated_at: string; // RFC3339
  generated_by: string;
}

export interface GenerateExportRequest {
  version_id?: string;
  profile: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Release
// ─────────────────────────────────────────────────────────────────────────────

export interface Release {
  release_id: string;
  case_id: string;
  recipient: string;
  method: string;
  reference_id: string;
  seal_hash: string;
  released_at: string; // RFC3339
  released_by: string;
}

export interface LogReleaseRequest {
  recipient: string;
  method: string;
  reference_id: string;
  seal_hash: string; // hex-encoded 32-byte hash
}

// ─────────────────────────────────────────────────────────────────────────────
// Records (Notes, Milestones, Communications)
// ─────────────────────────────────────────────────────────────────────────────

export interface AddNoteRequest {
  title: string;
  body: string;
  tags?: string[];
}

export interface AddMilestoneRequest {
  title: string;
  outcome: string;
  tags?: string[];
}

export interface AddCommunicationRequest {
  channel: string;
  participants: string[];
  summary: string;
  tags?: string[];
}

// ─────────────────────────────────────────────────────────────────────────────
// System
// ─────────────────────────────────────────────────────────────────────────────

export interface SystemStatus {
  device_id: string;
  db_hash: string;
  integrity: "OK" | "Warning" | "Error";
  sync_status: "Local" | "Synced" | "Pending";
  version: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// API Response Wrappers
// ─────────────────────────────────────────────────────────────────────────────

export interface ApiResponse<T> {
  data: T;
}

export interface ApiListResponse<T> {
  data: T[];
  total: number;
}

export interface ApiError {
  error: string;
  code: string;
  details?: Record<string, unknown>;
}

// ─────────────────────────────────────────────────────────────────────────────
// Mutation Results
// ─────────────────────────────────────────────────────────────────────────────

export interface CreateCaseResult {
  case_id: string;
  event_id: string;
}

export interface AddObjectResult {
  object_id: string;
  event_id: string;
  content_hash: string;
}

export interface AddRecordResult {
  event_id: string;
}

export interface RecordEvidenceMetadataRequest {
  canonical_name: string;
  folder_path?: string;
  occurred_at?: string;
  collected_by: string;
  location: string;
  preservation: string;
  description: string;
}

export interface FinalizeVersionResult {
  version_id: string;
  event_id: string;
  snapshot_hash: string;
}

export interface GenerateExportResult {
  export_id: string;
  manifest_hash: string;
  output_path: string;
}

export interface LogReleaseResult {
  release_id: string;
  event_id: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Chain of Custody
// ─────────────────────────────────────────────────────────────────────────────

export interface CustodyEvent {
  custody_event_id: string;
  tenant_id: string;
  case_id: string;
  evidence_id: string;
  event_type: CustodyEventType;
  event_subtype?: string;
  from_custodian?: string;
  to_custodian?: string;
  from_location?: string;
  to_location?: string;
  handler_id?: string;
  handler_name: string;
  handler_title?: string;
  handler_org?: string;
  occurred_at: string;
  purpose: string;
  method?: string;
  conditions?: string;
  notes?: string;
  hash_at_event?: string;
  signature?: string;
  witness_name?: string;
  witness_id?: string;
  metadata: Record<string, unknown>;
  created_at: string;
}

export type CustodyEventType =
  | "intake"
  | "collection"
  | "transfer"
  | "examination"
  | "analysis"
  | "storage"
  | "retrieval"
  | "copying"
  | "return"
  | "disposal"
  | "release";

export interface CreateCustodyEventRequest {
  evidence_id: string;
  event_type: CustodyEventType;
  event_subtype?: string;
  to_custodian?: string;
  to_location?: string;
  purpose: string;
  method?: string;
  conditions?: string;
  notes?: string;
  witness_name?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Legal Holds
// ─────────────────────────────────────────────────────────────────────────────

export interface LegalHold {
  hold_id: string;
  tenant_id: string;
  case_id: string;
  hold_name: string;
  hold_type: LegalHoldType;
  description?: string;
  scope_notes?: string;
  issued_by: string;
  issued_at: string;
  effective_from: string;
  released_by?: string;
  released_at?: string;
  release_reason?: string;
  status: LegalHoldStatus;
  created_at: string;
  updated_at: string;
}

export type LegalHoldType =
  | "litigation"
  | "regulatory"
  | "investigation"
  | "audit"
  | "preservation";

export type LegalHoldStatus = "active" | "released" | "expired" | "superseded";

export interface CreateLegalHoldRequest {
  hold_name: string;
  hold_type: LegalHoldType;
  description?: string;
  scope_notes?: string;
}

export interface ReleaseLegalHoldRequest {
  release_reason: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Custodians
// ─────────────────────────────────────────────────────────────────────────────

export interface Custodian {
  custodian_id: string;
  tenant_id: string;
  case_id: string;
  legal_hold_id?: string;
  custodian_type: CustodianType;
  name: string;
  title?: string;
  department?: string;
  organization?: string;
  contact_email?: string;
  contact_phone?: string;
  notes?: string;
  acknowledged_at?: string;
  acknowledged_by?: string;
  status: CustodianStatus;
  created_by: string;
  created_at: string;
  updated_at: string;
}

export type CustodianType =
  | "person"
  | "system"
  | "department"
  | "third_party"
  | "device"
  | "location";

export type CustodianStatus =
  | "pending"
  | "acknowledged"
  | "collecting"
  | "complete"
  | "released";

export interface CreateCustodianRequest {
  legal_hold_id?: string;
  custodian_type: CustodianType;
  name: string;
  title?: string;
  department?: string;
  organization?: string;
  contact_email?: string;
  contact_phone?: string;
  notes?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Evidence Tags
// ─────────────────────────────────────────────────────────────────────────────

export interface EvidenceTag {
  tag_id: string;
  tenant_id: string;
  case_id: string;
  evidence_id: string;
  tag_category: TagCategory;
  tag_value: string;
  confidence?: number;
  applied_by: string;
  applied_at: string;
  reviewed_by?: string;
  reviewed_at?: string;
  notes?: string;
  metadata: Record<string, unknown>;
}

export type TagCategory =
  | "privilege"
  | "relevance"
  | "confidentiality"
  | "responsiveness"
  | "issue"
  | "hot"
  | "key"
  | "duplicate"
  | "foreign_language"
  | "redact"
  | "custom";

export interface CreateEvidenceTagRequest {
  evidence_id: string;
  tag_category: TagCategory;
  tag_value: string;
  confidence?: number;
  notes?: string;
}

// ─────────────────────────────────────────────────────────────────────────────
// Integrity Verification
// ─────────────────────────────────────────────────────────────────────────────

export interface IntegrityVerification {
  verification_id: string;
  tenant_id: string;
  case_id: string;
  evidence_id: string;
  verified_by: string;
  verified_at: string;
  expected_hash: string;
  actual_hash: string;
  hash_algorithm: string;
  is_valid: boolean;
  verification_method: VerificationMethod;
  notes?: string;
  metadata: Record<string, unknown>;
}

export type VerificationMethod = "automatic" | "manual" | "scheduled" | "export";

// ─────────────────────────────────────────────────────────────────────────────
// Redactions
// ─────────────────────────────────────────────────────────────────────────────

export interface Redaction {
  redaction_id: string;
  tenant_id: string;
  case_id: string;
  evidence_id: string;
  redaction_type: RedactionType;
  reason: string;
  coordinates?: Record<string, unknown>;
  text_ranges?: Record<string, unknown>;
  applied_by: string;
  applied_at: string;
  approved_by?: string;
  approved_at?: string;
  status: RedactionStatus;
}

export type RedactionType =
  | "pii"
  | "privileged"
  | "confidential"
  | "trade_secret"
  | "minor"
  | "witness_protection"
  | "other";

export type RedactionStatus = "pending" | "approved" | "rejected" | "applied";

export interface CreateRedactionRequest {
  evidence_id: string;
  redaction_type: RedactionType;
  reason: string;
  coordinates?: Record<string, unknown>;
  text_ranges?: Record<string, unknown>;
}
