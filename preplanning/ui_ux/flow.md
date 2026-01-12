# SĀKSHYA — Flows & Wireframes (Workspace Model)

## Scope
This document provides:
- **Flows** (step-by-step behavior) mapped to the new Workspace architecture (`structure.md`).
- **Wireframes** (low-fi layout) for the 3 Primary Views.

## Legend
- **Views**: `V01` (Dashboard), `V02` (Workspace), `V03` (Settings)
- **Panels**: `PNL01`..`PNL05`
- **Forms**: `F01`..`F07`
- **Cards**: `C01`..`C10`
- **Overlays**: `O01`..`O05`

---

## Wireframes (The "3 Views")

### V01 — Dashboard (Home)
```text
+--------------------------------------------------------------------------------+
| [LOGO] SĀKSHYA   [Search ⌘K]                          [User Avatar] [Settings] |
+--------------------------------------------------------------------------------+
|                                                                                |
|  Welcome back, Officer.                                                        |
|                                                                                |
|  +---------------------------------------------------------+  +-------------+  |
|  | RECENT CASES                             [+ New Case]   |  | SYSTEM      |  |
|  |---------------------------------------------------------|  |-------------|  |
|  | [Status] Case #102: Fraud Inv.   [Open]  [Last: 2m ago] |  | [OK] Store  |  |
|  | [Status] Case #099: Audit        [Open]  [Last: 1d ago] |  | [OK] Sync   |  |
|  | ...                                                     |  | [OK] Trust  |  |
|  +---------------------------------------------------------+  +-------------+  |
|                                                                                |
+--------------------------------------------------------------------------------+
```

### V02 — Case Workspace (The "IDE")
```text
+--------------------------------------------------------------------------------+
| [Home] / Cases / Case #102: Fraud Investigation / Timeline      [Export] [Sync]|
+----------------------+------------------------------+--------------------------+
| SIDEBAR (PNL01)      | MAIN STAGE (PNL02/05)        | UTILITY PANEL (PNL03/04) |
|                      | [Timeline] [Viewer] [Board]  | [Inspector] [Notepad]    |
| [Timeline]           |------------------------------|--------------------------|
| [Files]              | 10:42am [Note] (C03)         | INSPECTOR (Context)      |
|  > evidence/         |  "Suspect interviewed..."    |                          |
|    - doc1.pdf (C04)  |                              | Selected: doc1.pdf       |
|    - img2.png        | 10:45am [Object] (C03)       |                          |
| [Decisions]          |  [File: doc1.pdf]            | Hash: sha256:e3b0...     |
| [Exports]            |                              | Size: 1.2MB              |
|                      | 10:50am [AI] (C03)           | [View Provenance]        |
|                      |  "Summary generated..."      |                          |
|                      |                              |--------------------------|
|                      |                              | NOTEPAD (Persistent)     |
|                      |                              |                          |
|                      |                              | "Check timestamp on..."  |
|                      |                              |                          |
+----------------------+------------------------------+--------------------------+
| [ID: dev_01] [Integrity: OK] (C02)                     [Sync: Offline]         |
+--------------------------------------------------------------------------------+
```

### V03 — Settings
```text
+--------------------------------------------------------------------------------+
| [Back] Settings                                                                |
+----------------------+---------------------------------------------------------+
| [Identity]           | IDENTITY MANAGEMENT                                     |
| [Keys]               |                                                         |
| [Device]             | Name: Officer K                                         |
| [Export Profiles]    | Role: Investigator                                      |
|                      |                                                         |
|                      | KEY STATUS                                              |
|                      | Active Key: key_8f7a... (Created: Jan 1)                |
|                      | [Rotate Key] (Requires 2FA)                             |
|                      |                                                         |
+----------------------+---------------------------------------------------------+
```

---

## Flow-to-UI Mapping

| Flow | Goal | Entry | Primary UI | Action |
|---|---|---|---|---|
| A | Create case | V01 | F01 (Inline) | Create -> Nav to V02 |
| B | Capture note | V02 | PNL04 (Notepad) | Type -> Cmd+Enter |
| C | Add file | V02 | PNL01 (Dropzone) | Drag -> F03 (Import) |
| D | Log Message | V02 | PNL03 -> F02 | Fill Form -> Save |
| E | Log Milestone | V02 | PNL03 -> F02 | Fill Form -> Save |
| F | AI Proposal | V02 | PNL03 (AI) | Ask -> F04 -> Save |
| G | Versioning | V02 | Tab: Grid -> F05 | "Finalize" -> Confirm |
| H | Exporting | V02 | Tab: Grid -> F06 | Select -> Download |
| I | Verification | V02 | Footer -> C02 | Click -> Report |
| J | Release | V02 | Tab: Grid -> F07 | Select Export -> Release |
| K | External Verify | V01 | Drag/Drop | Overlay -> Report |
| L | Evidence Review | V02 | Tab: Viewer | Annotate/Redact |
| M | Trace Lineage | V02 | PNL03 (Insp.) | Click "Provenance" |

---

## Detailed Flows

### Flow A — Create Case
1. **User** clicks `+ New Case` on V01.
2. **System** shows inline row (F01).
3. **User** types "Operation X".
4. **System** creates DB, navigates to V02.

### Flow B — Capture Note (Scratchpad)
1. **User** is viewing Timeline (V02).
2. **User** clicks Notepad (Right Panel).
3. **User** types note.
4. **User** hits `Cmd+Enter`.
5. **System** saves event, clears pad (or keeps as draft if configured).
6. **Timeline** updates with new Note Event.

### Flow C — File Ingest
1. **User** drags `report.pdf` onto Sidebar (PNL01).
2. **Right Panel** changes to "Import Mode" (F03).
3. **System** shows hashing progress.
4. **User** adds context ("Found on desktop").
5. **User** clicks Save.
6. **System** commits Object and Event.

### Flow L — Redaction (Derived Artifact)
1. **User** opens `doc.pdf` in Viewer Tab (PNL05).
2. **User** selects text. Right-click "Redact".
3. **System** prompts for "Reason" (Overlay O05).
4. **User** confirms.
5. **System** generates `doc_redacted.pdf`.
6. **System** records `RedactionEvent` linking Original -> Derived.
7. **Viewer** switches to Derived copy.

### Flow M — Trace Provenance
1. **User** selects `doc_redacted.pdf` in File Tree.
2. **Inspector** (PNL03) shows Metadata.
3. **User** clicks "Provenance Graph".
4. **Panel** expands to show:
   `[Original] --(Redacted by User X)--> [Derived]`
