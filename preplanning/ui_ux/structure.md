# SĀKSHYA — UI Structure (Views, Panels, Forms, Cards)

## Scope
This document defines **where things go** in the SĀKSHYA UI.
It shifts from a "webpage" model to a **"Workspace" model** (high density, low navigation).

## Core Structural Concept: The "3 Views"
Instead of 10 separate pages, the app has **3 Primary Views**:

1.  **V01 — Dashboard**: Global entry point.
2.  **V02 — Case Workspace**: The "IDE" where 95% of work happens.
3.  **V03 — Settings**: Global configuration.

Everything else (Forms, Details, Reports) lives in **Panels** or **Overlays**.

## Naming / reference IDs
- **Views**: `V01` .. `V03`
- **Panels**: `PNL01` .. `PNL05` (Persistent UI regions)
- **Forms**: `F01` .. `F07`
- **Cards**: `C01` .. `C10`
- **Overlays**: `O01` .. (Drawers/Popovers/Dialogs)

---

## View Map

### V01 — Dashboard (Home)
**Purpose**: Global situational awareness.
**Regions**:
- **Header**: Search, User Profile.
- **Main**: Case List Table (Dense).
- **Side/Bottom**: System Health (Storage, Sync, Integrity).

**Components**:
- `F01` (Create Case - Inline)
- `C01` (Case Summary Row)
- `C02` (System Status Card)

### V02 — Case Workspace (The "IDE")
**Purpose**: The single screen for managing a case.
**Layout**: 3-Column Resizable (Sidebar | Stage | Utility Panel).

#### Region A: Sidebar (Context)
- **Case Switcher**: Dropdown.
- **Navigation**:
  - Timeline
  - Files (Tree)
  - Decisions
  - Exports & Versions
- **Integrity Footer**: Device ID, Hash.

#### Region B: Main Stage (Work)
**Dynamic Tabs**:
- **Tab: Timeline** (Default): Chronological event log.
- **Tab: Viewer**: Evidence file viewer (PDF/Image/Text).
- **Tab: Board**: Dictionary/Decisions.
- **Tab: Grid**: Exports/Versions list.

#### Region C: Utility Panel (Auxiliary)
**Context-Aware**:
- **Inspector** (Default when item selected): Metadata, Provenance, Hash.
- **Notepad**: Always available text capture.
- **AI Assistant**: Structured help.
- **Release Form**: When exporting.

**Uses**:
- Forms: `F02` (Note), `F03` (File), `F04` (AI), `F07` (Release).
- Cards: `C03` (Event), `C04` (Evidence), `C08` (Verify Report).

### V03 — Settings
**Purpose**: Device and identity management.
**Regions**:
- Identity & Keys.
- Device Config.
- Export Profiles.

---

## Panels (Persistent Regions in Workspace)

### PNL01 — File Tree
Where: V02 Sidebar.
Content: Hierarchical folder/file list of case objects.

### PNL02 — Timeline List
Where: V02 Main Stage (Tab).
Content: Dense table of events.

### PNL03 — Inspector
Where: V02 Utility Panel.
Content:
- **Header**: Item Title + Type.
- **Metadata**: Key/Value pairs (copyable).
- **Provenance**: Graph/Link view.
- **Integrity**: Hash check.

### PNL04 — Integrated Notepad
Where: V02 Utility Panel.
Content: Rich text area. Auto-saving.

### PNL05 — Evidence Viewer
Where: V02 Main Stage (Tab).
Content: Source View | Text View | Annotate View.

---

## Forms (7)

### F01 — Create Case
**Type**: Inline Row / Non-modal.
**Fields**: Title, Category, Status.
**Success**: Redirects to V02.

### F02 — Capture Record (Note / Message / Milestone)
**Type**: Utility Panel Form.
**Fields**: Title, Body, Tags.
**Variants**: Message (+Channel/Time), Milestone (+Outcome).

### F03 — File Intake
**Type**: Utility Panel (Import Mode).
**Fields**: Dropzone, Title, Chain-Context (Location/Handler).

### F04 — AI Proposal
**Type**: Utility Panel (AI Mode).
**Fields**: Prompt/Action, Evidence Links, Output Preview.

### F05 — Finalize Version
**Type**: Overlay (Dialog).
**Fields**: Purpose, Message.

### F06 — Export Pack
**Type**: Main Stage (Grid Action).
**Fields**: Profile, Version.

### F07 — Record Release
**Type**: Utility Panel.
**Fields**: Recipient, Method, Reference.

---

## Cards (10) — "Summary Blocks"

### C01 — Case Row
Used in: V01 Dashboard.
Content: Status Badge, Title, Last Active, Owner.

### C02 — Integrity Status
Used in: V02 Footer / V01 Dashboard.
Content: Verified/Broken Badge, Hash Short, Last Check.

### C03 — Event Row
Used in: PNL02 Timeline.
Content: Time, Actor, Action, Summary, Badge.

### C04 — Evidence Card
Used in: PNL01 File Tree / PNL03 Inspector.
Content: Icon, Name, Size, Hash.

### C05 — Decision/Dictionary Item
Used in: V02 (Board Tab).
Content: Status, Title, Evidence Count.

### C06 — Version Row
Used in: V02 (Grid Tab).
Content: Version ID, Message, Author, Signed?.

### C07 — Export Row
Used in: V02 (Grid Tab).
Content: Profile, Date, Seal Hash.

### C08 — Verification Report (Compact)
Used in: PNL03 Inspector.
Content: Status, Checks Passed/Failed.

### C09 — AI Run Summary
Used in: PNL03 Inspector (Trace).
Content: Model, Tokens, Approval Status.

### C10 — Release Receipt
Used in: PNL02 Timeline.
Content: Recipient, Method, Time.

---

## Overlays (O)

### O01 — Global Search (Cmd+K)
Type: Centered Command Palette.
Content: Search cases, files, events.

### O02 — Image Lightbox
Type: Fullscreen Overlay.
Content: Quick view of image evidence.

### O03 — Trace Detail
Type: Right Sheet (pushes content).
Content: Deep technical trace of AI/System actions.

### O04 — Citation Preview
Type: Popover (on hover).
Content: Source text snippet.

### O05 — Redaction Confirmation
Type: Alert Dialog.
Content: "This will create a new derived artifact. Original preserved."

