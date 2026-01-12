# SĀKSHYA — UX Specification (Trust-Heavy, Offline-First, Proof-Ready)

## Scope
This document specifies **how SĀKSHYA behaves for real operators**:

- Personas and operating contexts
- Information architecture (IA)
- Primary journeys and critical flows
- Error states and edge cases
- Keyboard-first interaction model
- Trust and proof UX

## Audience & usability goals (multi-role)
SĀKSHYA must be usable by:
- **Non-technical professionals**: lawyers, police, doctors, accountants, investigators.
- **Technical/security teams**: engineering, IT, SecOps/DFIR, compliance, auditors.

Usability definition (NIST/ISO 9241-11): the extent to which a product can be used by specified users to achieve goals with **effectiveness, efficiency, and satisfaction in a specified context of use**.
- Source: https://csrc.nist.gov/glossary/term/usability

Design implications:
- **Default is simple**: plain language labels, minimum required fields, obvious next step.
- **Advanced detail is available on demand** (progressive disclosure), not forced on everyone.
- **AI never “hides its work”**: citations, inputs, approvals, and traceability are first-class UX.

It is grounded in real-world constraints observed in:

- Chain-of-custody practices (chronology, handlers, tamper evidence)
  - https://en.wikipedia.org/wiki/Chain_of_custody
  - https://pmc.ncbi.nlm.nih.gov/articles/PMC10000967/

- Audit logging requirements (actor/time/impacted entity, immutability)
  - https://www.datadoghq.com/knowledge-center/audit-logging/

- Offline-first UX guidance (status bar only when relevant, timestamps, manual sync, actionable errors)
  - https://developers.google.com/open-health-stack/design/offline-sync-guideline

- Regulated controls around access + accountability + signatures
  - https://www.fda.gov/regulatory-information/search-fda-guidance-documents/part-11-electronic-records-electronic-signatures-scope-and-application

## Problem cases SĀKSHYA must solve (real pain)
These are the failure modes that make evidence systems collapse in audits/court:

1. **“We can’t prove who touched what, when.”**
   - Missing handlers, missing timestamps, unclear actor identity.

2. **“We can’t prove nothing changed.”**
   - Files renamed, re-uploaded, edited, or copied without integrity sealing.

3. **“We can’t reconstruct the story.”**
   - Notes exist but not tied to events, files, decisions, or milestones.

4. **“The tool required internet at the worst moment.”**
   - Field capture fails; staff keep paper notes, later retype and lose provenance.

5. **“Auditors can’t interpret our system.”**
   - UI is too clever; proof is hidden; exports are inconsistent.

SĀKSHYA UX design goal: **prevent these outcomes by default**.

## UX principles (non-negotiable)
- **Chronology-first**: every record is a timestamped event.
- **Actor-first**: every record shows who performed it (human or AI).
- **Proof-visible**: integrity state is always present (badge + footer).
- **Append-only mental model**: edits are corrections, never silent overwrites.
- **Offline-authoritative**: capture never blocks on network.
- **Few pages, repeat patterns**: tables + drawers + capture panel.

Additional non-negotiables for mixed technical skill levels:
- **Plain-language-first**: prefer “Record release” over “Emit disclosure event”. Define acronyms when first used.
- **Progressive disclosure**: show the minimum proof cues needed to act safely; reveal deep proof/audit/trace on request.
  - Source: https://www.nngroup.com/articles/progressive-disclosure/
- **Dangerous actions are deliberate**: high-risk actions require visible friction (inline confirmation, policy gating, and where needed 2FA / two-person rule).
- **AI is a restricted actor**: AI may propose; humans approve/commit; all AI claims require evidence links and traceability.

## Personas
### 1) Case Operator (primary, non-technical-first)
Examples: lawyer, police investigator, clinician, accountant, paralegal, compliance analyst.

Context:
- time pressure, interruptions, and handoffs are normal
- some work happens in the field (limited connectivity, imperfect devices)

Needs:
- rapid capture (notes/files/messages) with minimal clicks
- plain language and predictable patterns (tables + drawers + capture panel)
- confidence that every capture is recorded locally and later defensible

### 2) Reviewer / Approver
Examples: counsel, manager, CISO, medical director, audit lead.

Needs:
- read-only review
- clear diffs between versions (“what changed since last sign-off?”)
- export packs + verification reports suitable for third parties
- ability to approve/reject AI proposals with citations and trace

### 3) Evidence Custodian / Admin
Examples: evidence clerk, system admin, IT/security administrator.

Needs:
- device identity and enrollment status
- key management (creation, rotation, revocation)
- access control + sharing governance
- auditability and policy enforcement for dangerous actions

### 4) Security/DFIR Analyst (power user)
Examples: incident responder, SOC analyst, forensics engineer.

Needs:
- bulk intake (folders/zip) and fast filtering/search
- strong provenance: “show me exactly which artifacts support this claim”
- deterministic exports for disclosure and incident reporting

### 5) AI Assistant (restricted actor)
Not a chat user.

It is invoked through workflows or structured forms.

Needs:
- structured output constraints
- must provide evidence links (claim-level citations)
- must not be allowed to “decide truth” without trace or approval

## Information architecture (IA)
SĀKSHYA is operable in **3 Primary Views** (Workspaces), not a sprawling website.

1.  **Dashboard** (Global Overview)
2.  **Case Workspace** (The "IDE" for a specific case)
3.  **Settings** (System Config)

### The Case Workspace (Context Preservation)
Inside a case, the user **never leaves the workspace**.
- **Timeline** is a tab in the Main Stage.
- **Evidence** is viewed in the Main Stage (split or full).
- **Capture/Notes** happen in the Right Utility Panel (always available).
- **Inspecting** an object happens in the Right Utility Panel (context-aware).

### Experience layers (simple first, power-user on demand)
Every major screen must have two layers:
- **Primary view (default)**: minimal columns, plain language, common actions.
- **Advanced view (opt-in)**: proof details, audit metadata, raw IDs/hashes, and traces.

Advanced details must be reachable via explicit actions (no hidden icon-only controls), e.g.:
- **Show proof details**
- **Show technical details**
- **View provenance**

DFIR note:
- Releases/handoffs are recorded from the **Export tab** within the Workspace.

## Core mental model (what users must understand)
### Case binding
- “Nothing exists outside a case.”
- UI enforces that every action is performed within a selected `case_id`.

### Append-only
- Users must expect that corrections create new facts.
- The UI must never appear to silently replace prior truth.

### Proof status
- Users must always know if:
  - chain is verified
  - events are unsigned
  - chain is broken
  - verification was never run

## Primary journeys and flows

## Flow A — Create a case (offline)
Entry: Dashboard.

Steps:
1. User clicks `+ New Case`.
2. Inline dialog (non-modal) appears.
3. User enters title, category.
4. On save:
   - System switches to **Case Workspace**.
   - Focus is on the "Notepad" in the Right Panel.

Success confirmation:
- Workspace loads.
- Toast: "Case #102 created locally."

## Flow B — Capture a note (The "Scratchpad")
Entry: Case Workspace.

Steps:
1. User clicks **Notepad** in Right Utility Panel (or presses `N`).
2. User types note.
3. User presses `Cmd+Enter` or clicks "Save as Record".
   - *Alternative*: User just leaves it as a "Draft" (auto-saved).

System response:
- If saved as record: Timeline updates immediately.
- If draft: Persists across sessions until cleared.

## Flow C — Add a file (object capture)
Entry: Case Workspace.

Steps:
1. User drags file into **File Tree** (Left Panel) or **Timeline** (Center).
2. Right Panel switches to **Import Mode**:
   - Shows progress of hashing.
   - User adds title/description.
   - Optional: Add chain-of-custody context (location, handler).
3. Save.

System response:
- Timeline shows `ObjectAdded`.
- File appears in File Tree.
- Inspector shows "Verified" hash status.

## Flow D — Record a message / communication
Entry: Case Workspace > Right Panel > "Log Communication".

Steps:
1. Select "Log Comm".
2. Enter details (Who, When, What).
3. Save.

## Flow E — Add milestone
Entry: Case Workspace > Right Panel > "Log Milestone".

Steps:
1. Enter title + outcome.
2. Save.

## Flow F — AI structured contribution (no chat)
Entry: Case Workspace > Right Panel > "AI Assistant".

Allowed AI actions:
- **Summarize Selection** (reads selected rows/text).
- **Find Connections** (search).
- **Draft Explanation**.

Hard rules:
- **Citations Required**: AI output in the panel includes clickable citation numbers `[1]`.
- **Hover to Verify**: Hovering `[1]` shows the source text snippet in a popover.
- **Commit to Timeline**: AI output is ephemeral until the user clicks "Save as Note/Decision".

## Flow G — Create a version (checkpoint)
Entry: Case Workspace > Top Bar > "Versions".

Steps:
1. Click `Snapshot Version`.
2. Enter message ("Pre-discovery handoff").
3. Confirm.

## Flow H — Generate export
Entry: Case Workspace > "Exports" Tab.

Steps:
1. Select Version.
2. Click `Export Pack`.
3. Select Profile (e.g., "Full Audit" or "Redacted").
4. Download.

## Flow I — Verify integrity
Entry: Dashboard > "System Health" OR Case Workspace > Footer > "Integrity".

Steps:
1. Click Integrity Badge.
2. Inspector Panel shows "Verification Report".
   - Live check runs.
   - Green checks animate.
   - Report text available for copy.

## Flow J — Record a release / handoff
Entry: Case Workspace > "Exports" Tab.

Steps:
1. Select an existing Export.
2. Click `Log Release`.
3. Right Panel shows "Release Form":
   - Recipient.
   - Method.
4. Save.

## Flow K — Verify external pack
Entry: Dashboard.

Steps:
1. Drag `.zip` onto Dashboard.
2. System runs verification.
3. Shows Report Overlay:
   - "Valid Export from Tenant X".
   - "Contains Case Y".
   - "Integrity OK".

## Flow L — Evidence review & redaction
Entry: Case Workspace > Main Stage (Viewer Tab).

Steps:
1. Select file in File Tree.
2. Main Stage shows file (PDF/Image/Text).
3. User selects text/area.
4. Context Menu: "Redact" or "Highlight".
5. If Redact:
   - Reason required (Right Panel).
   - **New Artifact** created (Original hidden from export, new one visible).
   - Timeline records `RedactionEvent`.

## Flow M — Review & approve an AI proposal
Entry: Case Workspace > "Decisions" Tab (Board).

Steps:
1. User sees "Pending AI Proposals" column.
2. Click card.
3. Right Panel shows details:
   - "Proposed Summary".
   - "Evidence: [Doc A], [Doc B]".
4. User reviews evidence.
5. Action: `Approve` or `Reject`.

## Flow N — Trace provenance
Entry: Inspector Panel (Right Side).

Steps:
1. Select any item in Timeline or File Tree.
2. Inspector shows "Provenance" section.
3. Visualization:
   - `[Event A] --> [Object B] --> [Redaction C]`
4. Click any node to jump to it.

## Dangerous action safeguards (policy + friction)
Dangerous actions include:
- external disclosure (export + release/handoff)
- permission changes and share links
- key rotation/revocation
- irreversible redaction

Safeguards:
- inline confirmations (no modal dependency)
- preflight summary (“what will change / who will gain access / what is irreversible”)
- policy gating (block by default when integrity is broken)
- where required: 2FA and/or two-person rule

Reference patterns:
- https://www.smashingmagazine.com/2024/09/how-manage-dangerous-actions-user-interfaces/

## Keyboard-first interaction model
Required shortcuts:
- `Ctrl+K`: global search
- `N`: focus note capture
- `F`: focus file capture
- `M`: focus message capture
- `V`: create version
- `E`: export
- `Shift+V`: verify
- `Esc`: close drawer

Table navigation:
- arrow keys move row selection
- enter opens drawer
- `c` opens “correct record” when drawer open

## Trust UX (how the system signals reliability)
### Always-on proof strip
Footer always shows:
- device id
- db fingerprint/hash
- kernel version

### Proof badges are not decorative
A proof badge must have:
- text (Verified/Unsigned/Broken)
- icon
- tooltip explaining what it means

### Reduce “mystery meat”
- hashes are copyable
- chain head is visible
- signature status is visible
- verification report is exportable

### AI trust calibration (avoid overtrust)
- AI outputs are clearly labeled as suggestions until approved.
- Citations are claim-level and openable to the exact supporting excerpt.
- Missing evidence is explicit (“No supporting evidence linked”).
- “Show trace” exists for auditors and security teams, but does not clutter the default view.

## Offline-first UX (current + future)
Even before cloud sync exists, the UI must behave offline-first:

- Operations never require internet.
- The system must clearly communicate local persistence.

When replication exists, follow these patterns:
- status bar appears only when relevant
- show last sync time
- provide manual sync
- error messages are actionable

Source: https://developers.google.com/open-health-stack/design/offline-sync-guideline

## Error handling rules
Errors must be:
- specific (what failed)
- local (shown near the relevant screen/component)
- actionable (what to do next)

Examples:
- “Export failed: disk full. Free space and retry.”
- “Verification failed: missing blob <hash>. Evidence store may be incomplete.”
- “Release blocked: integrity verification is broken. Run verification and resolve before handoff.”
- “Import blocked: export pack verification failed. Do not rely on this pack.”
- “AI proposal blocked: missing citations. Link supporting evidence or request human-only entry.”

Never:
- generic “Something went wrong.”

## Edge cases (must be designed)
- **Clock skew**: timestamps must be recorded; UI should show device time warnings.
- **Unsigned events**: allowed, but shown as “Unsigned” not “Verified”.
- **Broken chain**: must trigger obvious warnings and disable certain actions by policy.
- **Duplicate uploads**: CAS dedup should show “already stored” instead of re-uploading.
- **Large files**: progress + resume not required initially, but must not freeze UI.
- **Concurrent edits**: append-only avoids conflicts; UI must prevent “editing in place”.
- **Export interrupted**: show partial output handling (delete/retain) and clear retry behavior.
- **Missing keys**: signature verification may show “Key unavailable” instead of “Invalid”.
- **Release without export file**: allow release to be recorded only when policy allows; otherwise require regenerating export to compute/confirm seal.

## Acceptance criteria (UX)
SĀKSHYA UX is complete when:
- a first-time user can create a case in under 60 seconds
- a user can add a note/file/message offline without confusion
- a reviewer can verify integrity and understand the report
- a user can generate an export and record a release/handoff with recipient + method + seal
- a third party can verify an export pack offline and obtain a clear verification report
- an auditor can locate:
  - who did what
  - when
  - what changed
  - whether integrity is intact

## References
- Offline UX: https://developers.google.com/open-health-stack/design/offline-sync-guideline
- Audit logging: https://www.datadoghq.com/knowledge-center/audit-logging/
- Chain of custody overview: https://en.wikipedia.org/wiki/Chain_of_custody
- Chain of custody documentation details: https://pmc.ncbi.nlm.nih.gov/articles/PMC10000967/
- FDA Part 11 guidance: https://www.fda.gov/regulatory-information/search-fda-guidance-documents/part-11-electronic-records-electronic-signatures-scope-and-application
- Usability definition (NIST/ISO): https://csrc.nist.gov/glossary/term/usability
- Government design principles (user needs, simplicity, accessibility): https://www.gov.uk/guidance/government-design-principles
- Progressive disclosure: https://www.nngroup.com/articles/progressive-disclosure/
- Explainable AI + citation UX pitfalls: https://www.nngroup.com/articles/explainable-ai/
- Citation UI patterns: https://www.shapeof.ai/patterns/citations
- eDiscovery viewer + annotate patterns: https://learn.microsoft.com/en-us/purview/ediscovery-view-documents-in-review-set
- Dangerous actions UX patterns: https://www.smashingmagazine.com/2024/09/how-manage-dangerous-actions-user-interfaces/
- Chain-of-custody checklist: https://nij.ojp.gov/nij-hosted-online-training-courses/law-101-legal-guide-forensic-expert/sources-scientific-evidence/testing-or-evaluating-evidence-and-writing-reports/chain-custody-typical-checklist
- Data lineage interaction patterns: https://docs.databricks.com/aws/en/data-governance/unity-catalog/data-lineage
- NIST AI RMF Playbook (oversight + governance framing): https://airc.nist.gov/airmf-resources/playbook/
