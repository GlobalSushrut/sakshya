# SĀKSHYA — UI Specification (Enterprise-Classic, Cyber-Boring)

## Scope
This document specifies the **UI system** (visual tokens, layout, component behavior, and page composition) for SĀKSHYA.

It is written so a frontend engineer can implement directly (Next.js + Tailwind + shadcn/ui recommended), without inventing missing UI layers.

## Aesthetic Philosophy: "Cyber-Boring" & "Google Enterprise"
The aesthetic is **utilitarian, high-density, and trustworthy**. It draws from the "old school" reliability of classic desktop software (Win95/Mac OS 9) but implemented with modern, flat design principles (Google Enterprise, Linear, Linear.app).

**Core Tenets:**
1.  **Data over Chrome**: Pixels should be spent on the evidence, not the container. Borders are subtle (`1px`), shadows are nonexistent or extremely minimal.
2.  **High Density, High Clarity**: Use dense tables and lists. Do not use "comfortable" spacing found in consumer apps. Professionals want to see 20 rows, not 5.
3.  **The "Workspace" Metaphor**: The user is *working* on a case, not just "browsing" it. The UI should feel like a cockpit or IDE (Integrated Development Environment) for evidence.
4.  **Predictable Placement**: Tools are always in the same place. Context switching is minimized by using split-screens and panels instead of full-page navigation.

## Audience & usability goals (multi-role)
SĀKSHYA must be usable by:
- **Non-technical professionals**: lawyers, police, doctors, accountants, investigators.
- **Technical teams**: engineering, IT, SecOps/DFIR, compliance, auditors.

The UI must prioritize usability as defined by NIST/ISO: enabling specified users to achieve goals with **effectiveness, efficiency, and satisfaction in a specified context of use**.
- Source: https://csrc.nist.gov/glossary/term/usability

Design stance (human-first):
- **Default view is simple** (plain language, minimal required fields, obvious next actions).
- **Proof is always visible**, but **proof detail is progressive** (summary first, deep detail on demand).
- **No hidden “magic”**: every AI action and every evidence transformation must remain explainable.

## Progressive disclosure (keep simple by default)
SĀKSHYA must avoid overwhelming non-technical users while still supporting deep inspection for auditors/security.

Progressive disclosure is required for:
- **Learnability** (new users)
- **Efficiency** (power users)
- **Lower error rate** (high-stakes workflows)
- Source: https://www.nngroup.com/articles/progressive-disclosure/

Rules:
- **Primary level**: the default page shows only the most common tasks and the minimum proof cues needed to act safely.
- **Secondary level**: expose advanced/rare details behind explicit affordances with strong “information scent” labels like:
  - **Show proof details**
  - **Show technical details**
  - **View provenance**
- **Avoid 3+ nesting levels** of disclosure. If you need more, simplify or regroup.

## AI transparency & accountability UI patterns
AI accountability must work for both:
- **A lawyer or clinician** who needs a defensible, readable explanation.
- **A security engineer** who needs to audit prompts, tools, and provenance.

Key UI requirements (trust calibration):
- **Citations must be claim-level** (next to the sentence they support), not buried.
- **Sources must be verifiable** (deep link to the relevant excerpt, highlight the cited span).
- **Missing/broken citations must be explicit**, not silently omitted.
- **Disclaimers must be prominent and actionable** (plain language + what to do next), not footers.
- **Avoid anthropomorphic language** (“I thought…”, “I believe…”). Use neutral phrasing.

Research references:
- Explainable AI + citations pitfalls: https://www.nngroup.com/articles/explainable-ai/
- Citation UI patterns: https://www.shapeof.ai/patterns/citations
- Government design principle: “Do the hard work to make it simple”: https://www.gov.uk/guidance/government-design-principles

Recommended UI composition for AI outputs:
- **Answer panel**: readable summary + structured fields (never only free-text).
- **Citations rail** (right side): sources list, grouped by claim.
- **Evidence preview** on hover: show quote/excerpt.
- **Trace tab (advanced)**: model id, prompt, tool calls, approvals, token usage, workflow/run linkage.

## Evidence review viewer (eDiscovery-inspired)
Evidence review needs a “legal-grade” viewer that supports:
- reading in native format
- fast scanning
- precise referencing (line numbers / page)
- redaction/annotation

Use an eDiscovery-style multi-view model:
- **Source view**: richest native rendering (closest to original).
- **Plain text view**: extracted text with **line numbers** and **search-hit highlighting**.
- **Metadata view**: toggleable metadata panel.
- **Annotate view**: markup + redaction tools + page navigation.

Reference implementation pattern (viewer modes + annotate tools):
- https://learn.microsoft.com/en-us/purview/ediscovery-view-documents-in-review-set

## Dangerous actions: confirmation & friction patterns
Dangerous actions are not only deletions; they include:
- granting/revoking permissions
- creating external share links
- recording a release/handoff
- irreversible redaction or export

Required patterns:
- **Inline guards** for medium-risk actions (prevent misclicks).
- **Two-factor confirmation** (email/OTP/push) for high-risk actions (ownership transfer, key rotation, external disclosure).
- **Undo** only for genuinely reversible actions.

Reference patterns:
- https://www.smashingmagazine.com/2024/09/how-manage-dangerous-actions-user-interfaces/

## Research-driven UI requirements (why the UI looks like this)
SĀKSHYA’s UI is shaped by how courts, auditors, and incident responders treat evidence systems:

- **Chain-of-custody credibility depends on complete, chronological documentation** including conditions of collection, identities of handlers, storage security, and each transfer/signature.
  - Source: https://en.wikipedia.org/wiki/Chain_of_custody
  - Source: https://pmc.ncbi.nlm.nih.gov/articles/PMC10000967/

- **Audit trails must be readable and immutable**, with clear actor/entity/time and enough context to reconstruct what happened.
  - Source: https://www.datadoghq.com/knowledge-center/audit-logging/

- **Offline-first UX must make state obvious** (saved locally vs. syncing, last update timestamps, manual sync, actionable error messages).
  - Source: https://developers.google.com/open-health-stack/design/offline-sync-guideline

- **Regulated environments emphasize access control + accountability** (authorized access, operational checks, authority checks, device checks, and e-signature accountability policies).
  - Source: https://www.fda.gov/regulatory-information/search-fda-guidance-documents/part-11-electronic-records-electronic-signatures-scope-and-application

These requirements translate into UI rules:

- **Truth is dense, tabular, and timestamp-first**.
- **Integrity is always visible** (footer + badges + report pages).
- **No “creative” layouts**; the UI must read like a secure case file.

## Visual identity
### Color tokens (CSS variables)
Use your palette as the default values.

```css
:root {
  /* Dark Mode Default */
  --bg: #0F1216;         /* Extremely dark grey, almost black */
  --surface-1: #161A20;  /* Panel backgrounds */
  --surface-2: #1E232B;  /* Input/Card backgrounds */
  --border: #2C323C;     /* Subtle borders */

  --text: #E6E8EB;       /* Primary text (high readability) */
  --text-2: #A9AFB7;     /* Secondary text (labels) */
  --text-3: #7B828C;     /* Tertiary text (placeholders, disabled) */

  /* Accents: STRICTLY FUNCTIONAL */
  --ok: #4DA3A1;         /* Teal: Verified, Safe, Completed */
  --warn: #C9A24D;       /* Gold: Warning, Pending, Unverified */
  --error: #A14D4D;      /* Red: Danger, Error, Broken Chain */
  --action: #4C6FAF;     /* Blue: Primary Actions, Selection */
}
```

### Accent usage rules
- **Never** use accent colors as full-width button fills (except rarely for primary CTAs in empty states).
- Accents are allowed as:
  - 2–3px left borders on badges
  - small dots/marks
  - tiny inline icons
  - thin focus outlines
  - text selection color

### Typography
- Primary: **IBM Plex Sans** (Humanist sans-serif, legible at small sizes)
- Mono: **IBM Plex Mono** (Hashes, IDs, seal values, code, technical data)

Type scale (Dense):
- Page title: 20px
- Panel header: 14px (Bold, Uppercase optional)
- Body text: 13px (Standard for high density)
- Table text: 13px
- Metadata/Mono: 11-12px

### Spacing, borders, and density
- Base spacing unit: 4px
- Default component padding:
  - table cells: 6px vertical / 12px horizontal (Dense!)
  - panels: 12px or 16px
- Border: 1px `--border` (solid, crisp)
- Radius: 4px (Small, "technical" look. Not 8px or 12px).
- Shadow: None usually. Use borders.

### Icons
- Use line icons (**Lucide** recommended).
- Default stroke: 1.5px.
- Size: 14px or 16px (small).

## Layout system: The "Case Workspace"
Instead of "pages", SĀKSHYA uses a **Workspace** model for case management. This reduces navigation and keeps context.

```text
┌─────────────────────────────────────────────────────────────┐
│ Global Header (Breadcrumbs | Search | User | Sync Status)   │
├─────────┬─────────────────────────┬─────────────────────────┤
│ Sidebar │ Main Stage              │ Right Utility Panel     │
│ (Nav &  │ (Timeline / Viewer /    │ (Inspector / Notepad /  │
│ Files)  │  Settings)              │  AI Chat)               │
│         │                         │                         │
│         │                         │                         │
│         │                         │                         │
├─────────┴─────────────────────────┴─────────────────────────┤
│ Status Footer (Device ID | Integrity Hash | Connection)     │
└─────────────────────────────────────────────────────────────┘
```

### 1. Sidebar (Context)
- **Collapsible**.
- **Case Switcher**: Dropdown at top.
- **Navigation**: "Timeline", "Files" (Tree view), "Decisions", "Reports".
- **Density**: Compact list.

### 2. Main Stage (Work)
- **Tabs**: Allow multiple views (e.g., "Timeline" and "Evidence #123").
- **Content**: The heavy lifting happens here.
- **Split Views**: Can split horizontally/vertically if needed (e.g. Compare versions).

### 3. Right Utility Panel (Auxiliary)
- **Context-aware**: Changes based on selection in Main Stage.
- **Inspector**: If an object is selected, shows metadata, chain-of-custody, hashes.
- **Notepad**: Always available "scratchpad" for the case.
- **AI Assistant**: Chat interface for queries.
- **Collapsible**: Can be hidden to give full width to Main Stage.

## Global UI elements

### Top Bar
- **Breadcrumb**: `Cases / Case #102 / Evidence` (Clickable).
- **Omni-Search**: `Cmd+K`. Search files, events, people, actions.
- **Action Area**: Contextual primary action (e.g., "Add Evidence", "Export").

### Footer (The "Forensic Strip")
Must always be visible to reassure the user of integrity.
- **Left**: Device ID (`dev_...`)
- **Center**: `Integrity: OK` (Green Shield) or `BROKEN` (Red Alert).
- **Right**: Sync Status (`Synced`, `Offline`, `Syncing...`).

## Core components

### Buttons (Technical)
- **Surface**: Border only, background matches surface.
- **Active/Pressed**: Darker background.
- **Primary**: Blue text, Blue border (Ghost style) or Blue background (Solid style, rare).

### Badges (Status Indicators)
- Small, rectangular, 4px radius.
- Text + 3px colored left border.
- Example: `[| Verified]` (Teal border), `[| Pending]` (Gold border).

### Dense Tables (The Workhorse)
- **Sticky Headers**: Always.
- **Row Actions**: Appear on hover (right side).
- **Zebra Striping**: Optional (subtle).
- **Font**: 13px IBM Plex Sans.
- **Mono Columns**: Hashes, IDs, Dates.

### The "File Tree" (File Manager)
- Hierarchical view of case objects.
- Icons for file types.
- Drag and drop support (future).
- Indentation: 12px per level.

### The "Integrated Notepad"
- A persistent text area in the Right Panel.
- Auto-saves.
- Supports "Quick Links" (drag an evidence item into the note to link it).

## Page specifications (Consolidated)

### View 1: Dashboard (Home)
- **List of Cases** (Recent / All).
- **Global Activity Stream** (What happened across all cases?).
- **System Health** (Storage, Sync, Integrity).

### View 2: Case Workspace (The "IDE")
This is where 95% of work happens.
- **Left**: File Tree & Navigation.
- **Center**:
  - **Timeline Mode**: The event log (chronological).
  - **Evidence Mode**: The viewer (Source/Text/Annotate).
  - **Board Mode**: Dictionary/Decisions (Cards).
- **Right**: Inspector (Metadata, Provenance, AI Chat).

### View 3: Settings & Admin
- Identity management.
- Key rotation.
- Export profiles.
- Device management.

## Accessibility requirements
- **Keyboard First**: Every panel and action must be reachable via keyboard.
- **Focus Indicators**: High contrast blue outline.
- **Screen Reader**: ARIA labels for all icon-only buttons.
- **Contrast**: `4.5:1` minimum for text.

## References
- Offline UX guidance: https://developers.google.com/open-health-stack/design/offline-sync-guideline
- Audit logging concepts: https://www.datadoghq.com/knowledge-center/audit-logging/
- Chain of custody overview: https://en.wikipedia.org/wiki/Chain_of_custody
- Chain of custody research discussion: https://pmc.ncbi.nlm.nih.gov/articles/PMC10000967/
- FDA Part 11 guidance (accountability/access controls): https://www.fda.gov/regulatory-information/search-fda-guidance-documents/part-11-electronic-records-electronic-signatures-scope-and-application
- Canonical JSON (RFC 8785): https://www.rfc-editor.org/rfc/rfc8785
- Reproducible archives notes: https://reproducible-builds.org/docs/archives/
- Government design principles (user needs, simplicity, accessibility): https://www.gov.uk/guidance/government-design-principles
- Progressive disclosure: https://www.nngroup.com/articles/progressive-disclosure/
- Explainable AI + citation UX pitfalls: https://www.nngroup.com/articles/explainable-ai/
- Citation UI patterns: https://www.shapeof.ai/patterns/citations
- eDiscovery viewer + annotate patterns: https://learn.microsoft.com/en-us/purview/ediscovery-view-documents-in-review-set
- Dangerous actions UX patterns: https://www.smashingmagazine.com/2024/09/how-manage-dangerous-actions-user-interfaces/
- Usability definition (NIST/ISO): https://csrc.nist.gov/glossary/term/usability
- Chain-of-custody checklist: https://nij.ojp.gov/nij-hosted-online-training-courses/law-101-legal-guide-forensic-expert/sources-scientific-evidence/testing-or-evaluating-evidence-and-writing-reports/chain-custody-typical-checklist

