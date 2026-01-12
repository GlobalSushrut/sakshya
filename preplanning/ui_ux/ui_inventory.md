# SĀKSHYA — UI Component Inventory (Figma Structure)

## 📦 Global Shell (Layouts)
The master frames that hold the application.

- **`Layout_Main`**
  - `TopBar` (Global Navigation)
    - `Breadcrumbs`
    - `SearchInput` (Cmd+K trigger)
    - `UserMenu`
  - `Sidebar_Left` (Navigation)
    - `CaseSwitcher`
    - `NavMenu` (Timeline, Files, Decisions, Exports)
  - `Content_Area` (Dynamic Slot)
  - `Footer_ProofStrip` (Always visible)
    - `DeviceID_Badge`
    - `Integrity_Badge` (OK/Broken)
    - `SyncStatus_Indicator`

---

## 🖥️ Views (Pages)
Top-level frames.

### `V01_Dashboard`
- **Layout**: `Layout_Main`
- **Regions**:
  - `Welcome_Header`
  - `CaseList_Table` (Dense)
  - `SystemHealth_Grid`
    - `Card_SystemStatus` (Storage)
    - `Card_SystemStatus` (Sync)

### `V02_CaseWorkspace`
- **Layout**: `Layout_Main` (Sidebar Expanded)
- **Regions**:
  - `Sidebar_Left` (Context: Current Case)
    - `Panel_FileTree` (See Panels)
  - `Main_Stage` (Tabbed Area)
    - `Tab_Timeline`
    - `Tab_EvidenceViewer`
    - `Tab_DecisionsBoard`
    - `Tab_ExportsGrid`
  - `Utility_Panel_Right` (Collapsible)
    - `Panel_Inspector` (Default)
    - `Panel_Notepad` (Persistent)
    - `Panel_AIAssistant`

### `V03_Settings`
- **Layout**: `Layout_Main`
- **Regions**:
  - `Settings_Nav` (Identity, Keys, Device, Profiles)
  - `Settings_Content`

---

## 🧩 Panels (Organisms)
Persistent, functional areas within Views.

### `PNL01_FileTree`
- **Usage**: V02 Sidebar.
- **Components**:
  - `Tree_Item` (Folder/File)
  - `DropZone` (File Import)

### `PNL02_TimelineList`
- **Usage**: V02 Main Stage.
- **Components**:
  - `Timeline_FilterBar`
  - `Timeline_Row` (Repeater)
    - `Card_EventSummary`

### `PNL03_Inspector`
- **Usage**: V02 Utility Panel.
- **States**:
  - **Empty**: "Select an item to inspect"
  - **Object Selected**:
    - `Header_Asset` (Icon + Name)
    - `Metadata_List` (Key/Value)
    - `Provenance_Graph` (Mini)
    - `Action_Bar` (View, Export)
  - **Event Selected**:
    - `Header_Event`
    - `Proof_Details` (Hash, Signature)

### `PNL04_Notepad`
- **Usage**: V02 Utility Panel.
- **Components**:
  - `Editor_Toolbar` (Bold, List, Link)
  - `TextArea_Rich`
  - `Status_SaveIndicator` ("Saved locally")

### `PNL05_EvidenceViewer`
- **Usage**: V02 Main Stage.
- **Components**:
  - `Viewer_Toolbar` (Zoom, Page, Mode Switch)
  - `Canvas_Source` (PDF/Image Render)
  - `Layer_Annotations` (Highlights/Redactions)

---

## 🃏 Cards (Molecules)
Reusable content blocks.

### `C01_CaseRow`
- **Usage**: Dashboard Case List.
- **Elements**: `Badge_Status`, `Text_Title`, `Text_Owner`, `Timestamp_LastActive`.

### `C02_IntegrityStatus`
- **Usage**: Footer, Dashboard.
- **Elements**: `Icon_Shield`, `Text_Status` ("Secure" / "Broken"), `Text_HashShort`.

### `C03_EventRow`
- **Usage**: Timeline.
- **Elements**: `Timestamp_Mono`, `Badge_Actor` (Human/AI), `Text_Action`, `Text_Summary`.

### `C04_EvidenceCard`
- **Usage**: File Tree, Inspector.
- **Elements**: `Icon_FileType`, `Text_Filename`, `Text_Size`, `Text_HashMono`.

### `C05_DecisionItem`
- **Usage**: Decisions Board.
- **Elements**: `Badge_Status` (Pending/Approved), `Text_Title`, `Counter_Evidence`.

### `C06_VersionRow`
- **Usage**: Versions Grid.
- **Elements**: `Text_VersionID`, `Text_Message`, `Avatar_Author`, `Icon_Signed`.

### `C07_ExportRow`
- **Usage**: Exports Grid.
- **Elements**: `Text_Profile`, `Timestamp_Generated`, `Text_SealHash`.

### `C08_VerifyReport`
- **Usage**: Inspector.
- **Elements**: `Banner_Status` (Green/Red), `List_Checks` (Chain, Snap, Sig).

### `C09_AIRunSummary`
- **Usage**: Inspector (Trace).
- **Elements**: `Text_ModelID`, `Badge_Risk`, `Counter_Tokens`.

### `C10_ReleaseReceipt`
- **Usage**: Timeline.
- **Elements**: `Text_Recipient`, `Text_Method`, `Timestamp_Released`.

---

## 📝 Forms (Molecules)
Input collections with validation.

### `F01_CreateCase`
- **Inputs**: `Input_Text` (Title), `Select_Category`, `Radio_Status`.
- **Actions**: `Button_Primary` ("Create").

### `F02_CaptureRecord`
- **Inputs**: `Input_Text` (Title), `Textarea_Body`, `Input_Tags`.
- **Variants**:
  - **Message**: +`Input_Date` (Occurred), +`Select_Channel`.
  - **Milestone**: +`Select_Outcome`.

### `F03_FileImport`
- **Inputs**: `DropZone`, `Input_Text` (Title), `Input_Text` (Location).
- **Feedback**: `Progress_Bar` (Hashing).

### `F04_AIProposal`
- **Inputs**: `Select_Action`, `Textarea_Prompt`, `List_EvidenceLinks`.
- **Preview**: `Card_AIOutput`.

### `F05_FinalizeVersion`
- **Inputs**: `Input_Text` (Purpose), `Textarea_Message`.
- **Display**: `Text_HashPreview`.

### `F06_ExportPack`
- **Inputs**: `Select_Profile`, `Select_Version`.

### `F07_ReleaseLog`
- **Inputs**: `Input_Text` (Recipient), `Select_Method`, `Input_Text` (Ref ID).

---

## 🗂️ Overlays (Transients)

### `O01_CommandPalette` (Cmd+K)
- **Type**: Centered Modal (Spotlight style).
- **Content**: Search results list.

### `O02_Lightbox`
- **Type**: Fullscreen Backdrop.
- **Content**: Image/Video player + Close button.

### `O03_TraceSheet`
- **Type**: Right Sheet (Slide-over).
- **Content**: JSON Tree View of technical trace.

### `O04_CitationPopover`
- **Type**: Tooltip (Rich).
- **Content**: Source text snippet + "Go to source" link.

### `O05_AlertConfirm`
- **Type**: Center Dialog (Small).
- **Content**: Title, Message, "Cancel", "Confirm (Destructive)".

---

## ⚛️ Atoms (Design Tokens)
The smallest building blocks.

### Typography
- `Type_PageTitle`: 20px Bold
- `Type_SectionHeader`: 14px Bold Uppercase
- `Type_Body`: 13px Regular
- `Type_Mono`: 12px IBM Plex Mono
- `Type_Label`: 11px Muted

### Buttons
- `Btn_Primary`: Blue Text + Border (Ghost).
- `Btn_Default`: Surface + Border.
- `Btn_Destructive`: Red Text + Border.
- `Btn_Icon`: 16px Icon (No border).

### Badges
- `Badge_Verified`: Teal Border (Left).
- `Badge_Pending`: Gold Border (Left).
- `Badge_Broken`: Red Border (Left).

### Inputs
- `Field_Text`: 1px Border, No Shadow.
- `Field_Select`: Native-like.
- `Field_Checkbox`: Square, Accent Check.

### Icons (Lucide)
- `Icon_Case` (Briefcase)
- `Icon_File` (FileText)
- `Icon_Time` (Clock)
- `Icon_Check` (ShieldCheck)
- `Icon_Alert` (TriangleAlert)
