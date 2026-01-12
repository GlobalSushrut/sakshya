# SĀKSHYA Platform Components (Backend + Paid Cloud)

This document defines the **6 backend/platform components** needed to keep SĀKSHYA **OSS‑friendly** while enabling **paid, usage‑based cloud features** (roughly **$10–$100/user/month** depending on volume).

SĀKSHYA already has an **offline‑authoritative Rust kernel** (append‑only event ledger + object store + deterministic exports). The platform below extends it with collaboration, scalable processing, and accountable high‑risk AI.

---

## 0) Why these components are real needs (validation from real-world sources)

### Digital evidence systems require more than “file storage”
Digital Evidence Management systems emphasize:
- **Secure storage** with encryption + access controls
- **Audit trails** and **tamper-evident seals**
- **Chain of custody management** (who accessed what, when, why)
- **Metadata management** and **evidence presentation/reporting**

This matches what NiCE describes as core aspects of Digital Evidence Management (collection/acquisition, secure storage, chain of custody, analysis, metadata, reporting, compliance).

### Chain of custody is a defined requirement
NIST defines **chain of custody** as tracking movement of evidence through collection/safeguarding/analysis by documenting:
- each handler
- date/time collected/transferred
- purpose for transfer

SĀKSHYA’s kernel already provides this for local actions; the cloud platform must preserve these same properties for shared workflows and AI actions.

### High-risk AI requires logging + human oversight
The EU AI Act requires, for high-risk AI systems:
- **automatic logging over the system’s lifetime** (Article 12)
- logging that supports traceability, post-market monitoring, and operation monitoring
- and **human oversight** features (Article 14), including enabling humans to:
  - understand capabilities/limits
  - detect anomalies
  - avoid over‑reliance
  - override or disregard outputs
  - interrupt/stop the system safely

This maps directly to your goal: **AI like n8n, but for accountable high‑risk agents**.

### Durable workflows + human approvals are standard patterns
Durable workflow platforms emphasize:
- retries + idempotency to avoid duplicate side effects
- long-lived state persistence
- wait/pause for external events (human approval)

Cloudflare Workflows describes durable step execution, wait-for-event, and lifecycle management, and Cloudflare’s Human-in-the-Loop guidance stresses long-term state persistence and review checkpoints.

### AI systems need observability + feedback loops
Modern LLM systems increasingly rely on:
- **traces/runs/threads**
- attaching metadata/tags
- collecting human feedback and evaluation results

(Representative example: LangSmith observability concepts.)

### Evidence memory must support **citations**
In real RAG systems, inline citations to source chunks are a common pattern (e.g., citation query engines that return statements with references). For SĀKSHYA this becomes: **every AI statement should cite event IDs, object hashes, and export seals**.

---

## 1) The 6 platform components (paid backend side)

These 6 components are the paid platform layer. The **Rust kernel remains OSS and offline-authoritative**, and all paid components integrate with it via open formats/APIs.

### Component 1 — **Cloud Control Plane** (Paid)
**Purpose:** multi-tenant foundation for everything else.

**Responsibilities**
- **Identity & access**
  - orgs/tenants, users, teams, roles
  - SSO/OIDC (later)
  - per-case permissions
- **Audit log (cloud-side)**
  - immutable audit events for admin + user actions
  - exportable to SIEM (enterprise feature)
- **Billing & metering**
  - track usage of workers, workflows, agents, storage, shares
- **Key management**
  - per-tenant keys, per-case encryption keys, rotation

**Data stores**
- Postgres (tenants/users/roles/billing)
- Audit log store (append-only table + hash chaining)

**Metering points**
- active seats
- storage GB-month
- external shares/viewers

---

### Component 2 — **Case Viewer + Sharing (“Canva-like”)** (Paid)
**Purpose:** a web workspace to view and share cases, with collaboration patterns similar to modern tools.

**Responsibilities**
- Case viewer UI
  - timeline, snapshot, objects, versions, releases
  - verification status
- Sharing & collaboration
  - **permissions**: view / comment / edit (like “anyone with the link can view/comment/edit” patterns)
  - guest links, expiring links, watermarking (enterprise)
  - comments anchored to evidence items
  - review/approval queues
- Disclosure packaging
  - generate shareable export packs and attach seal hashes to disclosures

**Data stores**
- Case metadata index (not authoritative)
- Comment/task store

**Metering points**
- number of shared links
- number of external viewers
- storage/egress

---

### Component 3 — **Workers (Execution Plane)** (Paid)
**Purpose:** scalable execution of heavy or sensitive jobs.

**Responsibilities**
- Job execution for:
  - OCR, transcription, parsing
  - hashing/verification checks
  - embeddings generation
  - redaction pipelines (image/video/audio/document)
  - malware scanning
- Isolation:
  - sandboxed runtimes
  - strict egress controls (enterprise)
- Provenance:
  - every job produces an output artifact + a provenance record

**Design requirements (from durable execution patterns)**
- idempotency keys for job requests
- retries with safe semantics
- deterministic artifacts where possible

**Data stores**
- queue (e.g., SQS/RabbitMQ/Redis)
- artifact store (S3-compatible)

**Metering points**
- compute seconds
- OCR pages
- GPU minutes
- number/size of artifacts

---

### Component 4 — **AI Workflows (“Agentic n8n for high-risk”)** (Paid)
**Purpose:** a workflow builder/orchestrator that is **audit-first**, **approval-first**, and safe for high-risk work.

This is not “just automation”. It is **governed AI execution**.

**Key requirements (validated by EU AI Act + HITL patterns)**
- Automatic logging of workflow/agent runs (Article 12-style)
- Human oversight checkpoints (Article 14-style)
- Ability to pause for human decisions and preserve state reliably

**Workflow model**
- Workflows are DAGs of typed nodes:
  - ingest → process → extract → summarize → request approval → export → release
- Nodes declare:
  - required permissions
  - data access scope (which case, which objects)
  - deterministic vs non-deterministic behavior
  - whether a human approval gate is required

**Critical features**
- Durable execution (pause/resume, retries)
- Human-in-the-loop gates (approve/reject/needs more info)
- Policy engine (block risky steps unless approved)
- Full execution trace with inputs/outputs

**Data stores**
- workflow definitions
- workflow execution history

**Metering points**
- number of workflow executions
- execution duration
- number of approval steps

---

### Component 5 — **AI Evidence Memory (“Case Brain”)** (Paid)
**Purpose:** convert case evidence into a **queryable memory** for AI and humans.

**Core rule:** memory must support **citations** back to authoritative evidence.

**Responsibilities**
- Build indexes from case data:
  - events + notes
  - object text (OCR/transcription)
  - extracted entities (people/orgs/locations)
  - timeline signals
- Provide retrieval APIs:
  - semantic search (vector)
  - keyword/metadata search
  - entity graph queries
- Provide citation objects:
  - event_id references
  - object_hash references
  - byte/line/page offsets where possible

**Why this is required**
High-risk AI cannot rely on “memory” without traceability. Every claim must be explainable and attributable to evidence.

**Data stores**
- vector store (pgvector/qdrant/weaviate)
- structured index (postgres)

**Metering points**
- embedding tokens
- indexed GB
- query volume

---

### Component 6 — **AI Agents (Accountable High-Risk Agents)** (Paid)
**Purpose:** agents that can operate on a case, but only via controlled tools and workflows.

**Responsibilities**
- Provide “agents” as products:
  - Investigation assistant
  - Legal summary/drafting assistant
  - Redaction assistant
  - Consistency checker
  - Timeline builder
- Enforce tool permissions:
  - read-only vs write
  - can the agent request export? record release?
- Produce a full audit trail:
  - which evidence was read
  - which tools were called
  - model version, prompts, outputs
  - citations attached to outputs

**Human oversight hooks**
- agents cannot finalize high-impact actions without approval
- “stop button” / kill switch for long-running agent runs

**Metering points**
- LLM tokens
- agent run time
- number of tool calls

---

## 2) Relationship to the OSS Kernel (how we stay OSS-friendly)

**OSS stays strong when:**
- the **kernel is authoritative**
- formats are open
- cloud features are optional

### OSS boundary
- **OSS:**
  - Rust kernel
  - case DB format + event schema
  - deterministic export pack format + verification
  - local CLI
- **Paid:**
  - cloud hosting
  - viewer/sharing UI
  - workflow engine
  - workers
  - evidence memory service
  - managed agent products

### Integration contract (kernel ↔ cloud)
- Cloud never “invents evidence.” It only:
  - receives export packs
  - runs processing with provenance
  - returns derived artifacts + citations
- When cloud or agents create new “facts” (e.g., conclusions, reports), they must be stored as **events** (append-only) to preserve chain-of-custody.

---

## 3) End-to-end data flows (high level)

### Flow A: Upload/Sync a case to cloud (for viewing/sharing)
1. Local kernel generates an export pack (sealed)
2. Cloud stores pack + verifies seal
3. Viewer shows the case read-only

### Flow B: Evidence processing (OCR / embeddings)
1. User selects objects to process
2. Workflow triggers worker jobs
3. Outputs stored as derived artifacts
4. Evidence memory indexes outputs with citations

### Flow C: AI agent report with citations + approval
1. Agent queries evidence memory
2. Agent produces draft with citations
3. Workflow pauses for approval
4. Human approves → kernel records a Version/Release event

---

## 4) What we should build first (practical roadmap)

### Phase 1 (fastest path to revenue + OSS-friendly)
- Cloud viewer + sharing of **export packs** (read-only)
- Basic evidence memory (search + citations)
- Basic workers (OCR + indexing)

### Phase 2
- Workflow engine with HITL approvals
- Agent products that only read + draft (no write actions)

### Phase 3
- Collaborative live cases (multi-user write)
- Advanced redaction, disclosure, SIEM export, SSO

---

## 5) Pricing / monetization hooks (designed into architecture)

To reach **$10–$100** based on volume:
- **$10–$20 (starter):** viewer + limited shares + limited indexing
- **$30–$60 (pro):** workflows + more worker compute + more indexing
- **$80–$100+ (team/enterprise):** SSO, SIEM export, longer retention, advanced redaction, policy engine

 Meter what is expensive:
 - worker compute
 - OCR pages / transcription minutes
 - embeddings and LLM tokens
 - storage and egress
 - number of external shares/viewers
 
 ---

 ## 6) Implementation blueprint (how we will code each component)

 This section answers: **what code we will write**, **where it will live**, and the **first APIs / tables / jobs** we implement for each paid component.

 ### 6.0 Common coding conventions (applies to all paid components)

 - **Service boundary**
   - Each component is an independently deployable service (or small set of services) with an HTTP API.
   - Async work happens via a queue + workers.
 - **Recommended languages**
   - Backend services: **Rust** (fits the existing kernel; reuse `sakshya-kernel` + `sakshya-types` where possible).
   - Viewer UI: **Next.js/TypeScript** (web app) plus a small backend-for-frontend API.
 - **API style**
   - JSON over HTTPS.
   - Versioned endpoints (`/v1/...`).
   - OpenAPI spec generated from code.
 - **AuthN/AuthZ**
   - User auth: session/JWT.
   - Service-to-service auth: short-lived internal tokens.
   - Every request resolves `tenant_id`, `actor_id`, and `case_id` (when applicable).
 - **Audit & traceability (non-negotiable)**
   - Every privileged action writes an append-only `audit_event` with a hash chain (`prev_hash` → `event_hash`).
   - Every workflow/job/agent run writes an execution trace (inputs/outputs + references).
 - **Metering (for pricing)**
   - Every billable action emits a `usage_event` (tokens, OCR pages, compute seconds, storage bytes, external shares/views).
 - **Objects and derived artifacts**
   - Export packs and derived artifacts are stored in an S3-compatible bucket.
   - Derived artifacts always carry provenance (`source_export_seal`, `source_object_hash`, tool/version used).
 - **Idempotency**
   - Mutating endpoints accept `Idempotency-Key`.
   - Jobs have deterministic `job_id` derived from (tenant, case, operation, inputs).

 ### 6.1 Component 1 — Cloud Control Plane: how we code it

 - **Code we write**
   - `services/control-plane-api/` (Rust HTTP API)
   - `crates/platform-authz/` (policy checks; shared)
   - `crates/platform-audit/` (append-only audit log writer; shared)
 - **Core APIs (v1)**
   - `POST /v1/tenants`
   - `POST /v1/users` / `POST /v1/invites`
   - `POST /v1/cases` (creates case metadata + default permissions)
   - `POST /v1/roles` / `POST /v1/permissions`
   - `GET /v1/audit-events` (filtered, exportable)
   - `POST /v1/usage-events` (internal only)
 - **Minimum DB tables (Postgres)**
   - `tenants`, `users`, `memberships`, `roles`, `case_permissions`
   - `audit_events` (append-only: `id`, `tenant_id`, `actor_id`, `action`, `object_ref`, `ts`, `prev_hash`, `event_hash`, `payload_canonical_json`)
   - `usage_events` (append-only: `meter`, `quantity`, `unit`, `tags`, `ts`)
 - **Background jobs**
   - billing rollups (daily)
   - retention enforcement (delete/archival schedules)
 - **Integration**
   - All other services call control plane for:
     - permission checks (who can see/edit which case)
     - audit logging + usage metering

 ### 6.2 Component 2 — Case Viewer + Sharing: how we code it

 - **Code we write**
   - `apps/case-viewer/` (Next.js UI)
   - `services/case-viewer-api/` (Rust or Node backend-for-frontend)
   - `services/export-pack-indexer/` (worker that ingests + indexes export packs)
 - **Core APIs (v1)**
   - `POST /v1/cases/{case_id}/imports` (upload or register an export pack; verify seal)
   - `GET /v1/cases/{case_id}/timeline` (read model for UI)
   - `GET /v1/cases/{case_id}/objects/{object_hash}` (signed URL or streamed)
   - `POST /v1/cases/{case_id}/comments` (anchored to event/object)
   - `POST /v1/cases/{case_id}/shares` (create share link)
   - `GET /v1/shares/{share_token}` (read-only view, optional password/expiry)
 - **Minimum DB tables**
   - `case_imports` (tracks imported export packs: `seal_hash`, `uploaded_by`, `verified_at`)
   - `case_read_models` (materialized JSON read model for fast UI)
   - `comments` (anchor: `event_id` or `object_hash`)
   - `share_links` (hashed token, expiry, permissions, watermark settings)
   - `share_link_events` (views, downloads)
 - **Kernel integration**
   - Verify export pack using the kernel’s verification logic (same determinism rules as offline).
   - Never modify evidence inside the pack; the viewer is read-only unless a workflow produces new events back to the case.

 ### 6.3 Component 3 — Workers (Execution Plane): how we code it

 - **Code we write**
   - `services/job-api/` (submit jobs, track status)
   - `services/worker-runner/` (pulls queue, runs job handlers)
   - `workers/*` (job implementations: OCR, embeddings, transcription, redaction)
 - **Core APIs (v1)**
   - `POST /v1/jobs` (submit with idempotency key)
   - `GET /v1/jobs/{job_id}` (status + outputs)
   - `POST /v1/jobs/{job_id}/cancel`
 - **Minimum DB tables**
   - `jobs` (append-only state transitions or a current-state table + history)
   - `job_attempts` (retry records)
   - `artifacts` (object store pointers + provenance)
 - **Queue contract**
   - Job message contains:
     - `tenant_id`, `case_id`, `job_id`
     - `operation` (e.g., `ocr_pdf`, `embed_text`)
     - `inputs` as references (object hashes, artifact ids)
 - **Provenance rules**
   - Every output artifact must reference:
     - source export seal and/or source object hash
     - tool version (OCR engine version, embedding model id)
     - parameters used

 ### 6.4 Component 4 — AI Workflows: how we code it

 - **Code we write**
   - `services/workflow-api/` (CRUD workflows, trigger runs, approvals)
   - `services/workflow-runtime/` (durable executor; can be Temporal-backed)
 - **Core APIs (v1)**
   - `POST /v1/workflows` (create definition)
   - `POST /v1/workflow-runs` (trigger)
   - `GET /v1/workflow-runs/{run_id}` (status + trace)
   - `POST /v1/workflow-runs/{run_id}/events` (external event / webhook / user decision)
   - `POST /v1/approvals/{approval_id}` (approve/reject)
 - **Minimum DB tables**
   - `workflow_definitions`
   - `workflow_runs`
   - `workflow_steps` (inputs/outputs, status, timestamps)
   - `approval_requests` (who must approve, what context, decision)
 - **Durability & HITL**
   - Steps must be retryable and idempotent.
   - Approval steps pause the run and wait for a decision event (can be days/weeks).
 - **Audit requirements**
   - Every step writes:
     - inputs (references only, not raw evidence)
     - outputs (references)
     - who approved what, when, and why

 ### 6.5 Component 5 — AI Evidence Memory: how we code it

 - **Code we write**
   - `services/evidence-memory-api/` (query + citation responses)
   - `services/evidence-indexer/` (ingestion pipeline)
 - **Core APIs (v1)**
   - `POST /v1/indexes` (create index for a case/export seal)
   - `POST /v1/indexes/{index_id}/ingest` (enqueue ingestion)
   - `POST /v1/query` (returns answers + citations)
   - `GET /v1/citations/{citation_id}` (fetch exact source reference)
 - **Data model requirements (citations)**
   - Every retrieved chunk stores:
     - `case_id`
     - `source_type` (`event`, `object`, `artifact`)
     - `source_ref` (event_id or object_hash)
     - `offsets` (page/byte/line ranges when available)
     - `source_export_seal` (so results are reproducible)
 - **Storage**
   - Vector index: pgvector/Qdrant.
   - Metadata store: Postgres.
 - **Ingestion pipeline**
   - Extract text → chunk → embed → store vectors → store citation metadata.

 ### 6.6 Component 6 — AI Agents: how we code it

 - **Code we write**
   - `services/agents-api/` (start runs, stream outputs, store traces)
   - `services/tool-gateway/` (all tool calls go through one permissioned gateway)
 - **Core APIs (v1)**
   - `POST /v1/agent-runs` (start)
   - `GET /v1/agent-runs/{run_id}` (status)
   - `POST /v1/agent-runs/{run_id}/feedback` (human feedback)
   - `POST /v1/tools/{tool_name}` (internal only; tool gateway)
 - **How agents stay accountable**
   - Every agent run is executed inside (or tightly coupled to) a workflow run.
   - Agents cannot perform high-impact actions directly; they must:
     - create a draft output + citations
     - request an approval step
 - **Trace storage**
   - Store:
     - model id, prompts, tool calls, outputs
     - evidence citations used
     - approval decisions
 - **Cost controls**
   - hard token budgets per run
   - rate limits per tenant
   - per-tool allowlists/denylists

 ---

 ## 7) References (sources used)

- EU AI Act Article 12 (Record‑keeping): https://artificialintelligenceact.eu/article/12/
- EU AI Act Article 14 (Human oversight): https://artificialintelligenceact.eu/article/14/
- NIST chain of custody definition: https://csrc.nist.gov/glossary/term/chain_of_custody
- NIST digital forensics definition: https://csrc.nist.gov/glossary/term/digital_forensics
- NiCE Digital Evidence Management overview: https://www.nicepublicsafety.com/glossary/digital-evidence-management
- Temporal idempotency + retries (durable execution concept): https://temporal.io/blog/idempotency-and-durable-execution
- Cloudflare Workflows features (durable steps / wait for event): https://developers.cloudflare.com/workflows/
- Cloudflare Human‑in‑the‑Loop best practices: https://developers.cloudflare.com/agents/concepts/human-in-the-loop/
- Cloudflare waitForEvent example (approval gate): https://developers.cloudflare.com/workflows/examples/wait-for-event/
- LangSmith observability concepts (runs/traces/feedback): https://docs.langchain.com/langsmith/observability-concepts
- LlamaIndex citation query engine example (inline citations): https://developers.llamaindex.ai/python/examples/query_engine/citation_query_engine/

---

## Next step

If you confirm this direction, I will turn this into a **foldered architecture pack** (e.g., `docs/architecture/`) with:
- per-component API contracts
- threat model + trust boundaries
- event schemas for cloud audit log + agent trace log
- metering schema for pricing
