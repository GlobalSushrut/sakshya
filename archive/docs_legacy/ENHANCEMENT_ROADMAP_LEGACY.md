# SĀKSHYA Enhancement Roadmap
## Deep Research Synthesis & Prioritized Implementation Plan

> **Research Date:** January 2026  
> **Sources:** NIST SP 800-86, NIJ Digital Evidence Manual, SWGDE Best Practices, EDRM Model, HIPAA Audit Requirements, WITNESS/Human Rights Documentation Standards

---

## 1. Research Findings: Workflow Patterns by Persona

### 1.1 Law Enforcement / Digital Forensics (NIST SP 800-86, SWGDE)

**Operational Workflow:**
1. **Preparation** → Compile asset list, set up monitoring, define event types
2. **Identification** → Recognize potential evidence sources (computers, mobile, IoT)
3. **Collection/Acquisition** → Use least-invasive techniques, hash immediately
4. **Preservation** → Secure storage, prevent cross-contamination, sanitize media
5. **Examination/Analysis** → Correlate events, identify indicators
6. **Documentation** → Chain of custody, evidence inventory, contemporaneous notes
7. **Reporting** → Detailed findings with hash verification

**Key Artifacts:**
- Chain of Custody forms (who, when, why, how)
- Evidence inventory with unique identifiers
- Hash values (MD5 + SHA-256 minimum, multi-algorithm recommended)
- Acquisition logs and screenshots
- Physical/logical state documentation
- Search warrant returns

**Pain Points:**
- Human error in documentation
- Cross-contamination between cases
- Volatile data capture complexity
- Third-party data production variability
- Encryption/anti-forensics challenges

---

### 1.2 Corporate Incident Response (NIST SP 800-61)

**Operational Workflow (4-Phase Cycle):**
1. **Preparation** → Asset inventory, baseline monitoring, response procedures
2. **Detection & Analysis** → Collect data, identify precursors/indicators, correlate events
3. **Containment, Eradication, Recovery** → Stop attack, remove malware, restore systems
4. **Post-Incident Activity** → Document lessons learned, improve processes

**Key Artifacts:**
- Incident timeline (what happened, when)
- System logs and network captures
- Affected asset inventory
- Containment action logs
- Recovery verification records
- Post-incident review reports

**Pain Points:**
- Delayed information availability
- Poor inter-team communication
- Incomplete containment leading to re-infection
- Lack of standardized documentation
- Missing baseline comparisons

---

### 1.3 Legal / Law Firm (EDRM 9-Phase Model)

**Operational Workflow:**
1. **Information Governance** → Retention policies, data mapping, secure disposal
2. **Identification** → Locate ESI custodians, issue legal holds
3. **Preservation** → Freeze data, prevent spoliation, document chain of custody
4. **Collection** → Gather ESI maintaining authenticity, native format preferred
5. **Processing** → De-duplicate, filter, convert formats
6. **Review** → Evaluate relevance, privilege, responsiveness (80% of litigation cost)
7. **Analysis** → Contextualize content, build case strategy
8. **Production** → Package evidence in agreed format with metadata
9. **Presentation** → Present in court/depositions with authenticity proof

**Key Artifacts:**
- Legal hold notices
- Custodian interviews/acknowledgments
- Collection logs with metadata
- Review tags (privilege, relevance, confidentiality)
- Production load files
- Chain of custody certificates

**Pain Points:**
- Data volume overwhelming (avg 130GB, 6.5M pages per case)
- Cost of review phase
- Emerging data types (chat apps, IoT, cloud)
- Cross-departmental coordination
- Balancing compliance with accessibility
- Spoliation risks

---

### 1.4 Healthcare / Medical Audit (HIPAA)

**Operational Workflow:**
1. **Access Control** → Role-based PHI access, minimum necessary standard
2. **Audit Logging** → Track all PHI access (user, time, action, resource)
3. **Breach Detection** → Monitor for unusual access patterns
4. **Retention** → 6-year minimum (longer per state law)
5. **Incident Response** → Document and report breaches

**Key Audit Trail Requirements:**
- Application-level: files opened/closed, records created/read/edited/deleted
- System-level: login attempts, device info, success/failure
- User-level: commands initiated, resources accessed
- Paper records: sign-out logs

**Pain Points:**
- Tracking access across multiple systems
- Maintaining logs for 6+ years
- Detecting unauthorized access vs. legitimate use
- Paper record tracking gaps

---

### 1.5 Human Rights Documentation (WITNESS, Syrian Archive)

**Operational Workflow:**
1. **Collection** → Gather online/offline evidence with source documentation
2. **Verification** → Authenticate content (geolocation, timestamp, metadata)
3. **Preservation** → Archive with chain of custody for court admissibility
4. **Contextualization** → Link to events, witnesses, locations
5. **Secure Sharing** → Protect sources while enabling legal use

**Key Artifacts:**
- Original capture with full metadata
- Verification documentation (OSINT analysis)
- Witness consent/protection records
- Archive manifests with hashes
- Redacted versions for public use

**Pain Points:**
- Content removal by platforms before preservation
- Verification of user-generated content
- Protecting source identity
- Long-term archive accessibility
- Cross-border legal admissibility

---

### 1.6 Individual / Personal Use

**Operational Workflow:**
1. **Capture** → Record incident with device (photo, video, audio, document)
2. **Immediate Preservation** → Store securely with timestamp
3. **Documentation** → Add context (what, when, where, who)
4. **Secure Storage** → Backup with integrity protection
5. **Selective Sharing** → Share with lawyer/authority while retaining original

**Key Artifacts:**
- Original files with EXIF/metadata intact
- Personal notes/context
- Timestamp proof
- Sharing/access logs

**Pain Points:**
- Technical complexity for non-experts
- Metadata stripping by messaging apps
- No professional guidance on preservation
- Proof of authenticity for legal use
- Fear of evidence tampering accusations

---

## 2. Cross-Persona Common Requirements

| Requirement | LE/Forensics | Corp IR | Legal | Medical | HR/NGO | Individual |
|-------------|:------------:|:-------:|:-----:|:-------:|:------:|:----------:|
| **Hash-based integrity** | ✓✓✓ | ✓✓ | ✓✓✓ | ✓ | ✓✓ | ✓ |
| **Chain of custody logs** | ✓✓✓ | ✓✓ | ✓✓✓ | ✓✓ | ✓✓ | ✓ |
| **Timestamp verification** | ✓✓✓ | ✓✓ | ✓✓ | ✓✓ | ✓✓✓ | ✓✓ |
| **Metadata preservation** | ✓✓✓ | ✓✓ | ✓✓✓ | ✓ | ✓✓ | ✓ |
| **Multi-user access control** | ✓✓ | ✓✓✓ | ✓✓ | ✓✓✓ | ✓✓ | - |
| **Audit trail (who/when/what)** | ✓✓✓ | ✓✓✓ | ✓✓ | ✓✓✓ | ✓✓ | ✓ |
| **Secure export/production** | ✓✓ | ✓ | ✓✓✓ | ✓ | ✓✓ | ✓ |
| **Long-term retention** | ✓✓ | ✓ | ✓✓ | ✓✓✓ | ✓✓✓ | ✓ |
| **Redaction capabilities** | ✓ | ✓ | ✓✓ | ✓✓✓ | ✓✓✓ | ✓ |
| **Offline operation** | ✓✓ | ✓ | ✓ | ✓ | ✓✓✓ | ✓✓✓ |
| **Simple UI for non-technical** | - | ✓ | ✓✓ | ✓✓ | ✓✓ | ✓✓✓ |

**Legend:** ✓✓✓ = Critical, ✓✓ = Important, ✓ = Nice-to-have, - = Not applicable

---

## 3. Gap Analysis: Current SĀKSHYA vs. Requirements

### 3.1 Current SĀKSHYA Capabilities
- ✅ BLAKE3 hash chain (append-only event log)
- ✅ Canonical JSON (RFC 8785)
- ✅ SQLite + CAS object store
- ✅ Offline-first architecture
- ✅ Deterministic exports with verification
- ✅ Case-based organization
- ✅ Basic metadata capture

### 3.2 Identified Gaps

| Gap | Impact | Persona Most Affected |
|-----|--------|----------------------|
| **No formal Chain of Custody forms** | High | LE, Legal |
| **Limited multi-user/role support** | High | Corp IR, Medical, Legal |
| **No legal hold workflow** | Medium | Legal |
| **Missing redaction tools** | Medium | Medical, HR, Legal |
| **No approval/sign-off workflow** | High | All organizational |
| **Basic report generation** | Medium | All |
| **No timestamp attestation service** | Medium | HR, Individual |
| **Limited bulk import with metadata** | Medium | Legal, Corp IR |
| **No custodian tracking** | Medium | Legal |
| **Missing evidence tagging/review** | High | Legal |
| **No cross-case search** | Low | LE, Legal |
| **Limited mobile capture integration** | Medium | Individual, HR |

---

## 4. Prioritized Enhancement Roadmap

### Track A: Individual Mode (Simplified)
*Target: Non-technical users, personal evidence, human rights activists*

#### Phase I1: Core Simplification (Weeks 1-4)
- [ ] **One-click capture** → Simplified evidence intake with auto-metadata
- [ ] **Guided documentation** → Wizard for adding context (what/when/where/who)
- [ ] **Visual timeline** → Show case events chronologically
- [ ] **Integrity badge** → Clear visual indicator of evidence authenticity
- [ ] **Simple sharing** → Generate verifiable export link/package

#### Phase I2: Trust & Verification (Weeks 5-8)
- [ ] **Timestamp attestation** → Optional external timestamping (RFC 3161 or blockchain)
- [ ] **Self-verification tool** → Allow anyone to verify export integrity
- [ ] **Mobile companion** → PWA or native app for field capture
- [ ] **Secure backup** → Encrypted cloud sync option

#### Phase I3: Accessibility (Weeks 9-12)
- [ ] **Multi-language support** → Internationalization
- [ ] **Offline resilience** → Full offline operation with sync
- [ ] **Accessibility compliance** → WCAG 2.1 AA

---

### Track O: Organization Mode (Full-Featured)
*Target: Law firms, corporations, law enforcement, healthcare*

#### Phase O1: Multi-User Foundation (Weeks 1-6)
- [ ] **Role-based access control (RBAC)** → Admin, Analyst, Reviewer, Auditor roles
- [ ] **User audit trail** → Track all user actions per HIPAA requirements
- [ ] **Organization/Team structure** → Hierarchical organization management
- [ ] **Case access permissions** → Per-case role assignments

#### Phase O2: Chain of Custody Formalization (Weeks 7-12)
- [ ] **Custody transfer workflow** → Formal handoff with signatures
- [ ] **Evidence intake forms** → Configurable intake with required fields
- [ ] **Custody report generation** → PDF/printable chain of custody reports
- [ ] **Custodian tracking** → Track evidence sources (EDRM Phase 2)

#### Phase O3: Legal Workflow (Weeks 13-18)
- [ ] **Legal hold management** → Issue, track, release legal holds
- [ ] **Evidence tagging** → Privilege, relevance, confidentiality tags
- [ ] **Review workflow** → Assign, review, approve evidence items
- [ ] **Production packaging** → EDRM-compliant export formats
- [ ] **Bates numbering** → Sequential evidence identification

#### Phase O4: Advanced Features (Weeks 19-24)
- [ ] **Approval workflows** → Multi-level sign-off for actions
- [ ] **Redaction tools** → Blur faces, mask PII, audio redaction
- [ ] **Bulk import with mapping** → CSV/manifest-based batch import
- [ ] **Cross-case analytics** → Search and analyze across cases
- [ ] **Integration APIs** → Connect with existing case management systems

---

## 5. Data Model Enhancements

### 5.1 New Entities Required

```
┌─────────────────────────────────────────────────────────────┐
│                    ORGANIZATION MODE                        │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Organization ──┬── Team ──┬── User ──── Role               │
│                 │          │                                │
│                 │          └── CaseAssignment               │
│                 │                    │                      │
│  Case ──────────┴──────────────────┬─┘                      │
│    │                               │                        │
│    ├── Evidence ──── CustodyEvent ─┤                        │
│    │       │                       │                        │
│    │       ├── Tag                 │                        │
│    │       ├── ReviewAction        │                        │
│    │       └── Redaction           │                        │
│    │                               │                        │
│    ├── LegalHold ──── Custodian    │                        │
│    │                               │                        │
│    ├── ApprovalRequest ────────────┘                        │
│    │                                                        │
│    └── Production ──── ProductionItem                       │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

### 5.2 Key Schema Additions

```sql
-- Chain of Custody Events
CREATE TABLE custody_events (
    id TEXT PRIMARY KEY,
    evidence_id TEXT NOT NULL REFERENCES evidence(id),
    event_type TEXT NOT NULL, -- 'intake', 'transfer', 'examination', 'return', 'disposal'
    from_user_id TEXT,
    to_user_id TEXT,
    occurred_at TEXT NOT NULL,
    location TEXT,
    purpose TEXT,
    notes TEXT,
    signature_hash TEXT, -- Ed25519 signature of event data
    event_log_id TEXT NOT NULL REFERENCES event_log(id)
);

-- Legal Holds
CREATE TABLE legal_holds (
    id TEXT PRIMARY KEY,
    case_id TEXT NOT NULL REFERENCES cases(id),
    hold_name TEXT NOT NULL,
    issued_at TEXT NOT NULL,
    issued_by TEXT NOT NULL REFERENCES users(id),
    released_at TEXT,
    released_by TEXT REFERENCES users(id),
    scope_description TEXT,
    status TEXT NOT NULL DEFAULT 'active' -- 'active', 'released', 'expired'
);

-- Custodians (Evidence Sources)
CREATE TABLE custodians (
    id TEXT PRIMARY KEY,
    case_id TEXT NOT NULL REFERENCES cases(id),
    legal_hold_id TEXT REFERENCES legal_holds(id),
    name TEXT NOT NULL,
    type TEXT NOT NULL, -- 'person', 'system', 'department', 'third_party'
    contact_info TEXT,
    acknowledgment_at TEXT,
    notes TEXT
);

-- Evidence Tags
CREATE TABLE evidence_tags (
    id TEXT PRIMARY KEY,
    evidence_id TEXT NOT NULL REFERENCES evidence(id),
    tag_type TEXT NOT NULL, -- 'privilege', 'relevance', 'confidential', 'custom'
    tag_value TEXT NOT NULL,
    applied_by TEXT NOT NULL REFERENCES users(id),
    applied_at TEXT NOT NULL,
    notes TEXT
);

-- Approval Workflows
CREATE TABLE approval_requests (
    id TEXT PRIMARY KEY,
    case_id TEXT NOT NULL REFERENCES cases(id),
    request_type TEXT NOT NULL, -- 'evidence_release', 'case_close', 'production', 'redaction'
    requested_by TEXT NOT NULL REFERENCES users(id),
    requested_at TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending', -- 'pending', 'approved', 'rejected'
    reviewed_by TEXT REFERENCES users(id),
    reviewed_at TEXT,
    decision_notes TEXT
);

-- User Audit Trail (HIPAA-compliant)
CREATE TABLE user_audit_log (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id),
    action TEXT NOT NULL, -- 'login', 'view', 'edit', 'delete', 'export', 'share'
    resource_type TEXT NOT NULL, -- 'case', 'evidence', 'report'
    resource_id TEXT,
    occurred_at TEXT NOT NULL,
    ip_address TEXT,
    user_agent TEXT,
    details TEXT -- JSON blob with action-specific data
);
```

---

## 6. UX Enhancements

### 6.1 Individual Mode UI Priorities
1. **Dashboard simplification** → Single "Add Evidence" button, clear case list
2. **Guided intake wizard** → Step-by-step with validation
3. **Trust indicators** → Green checkmarks for verified, warnings for issues
4. **One-click export** → "Share with Lawyer" / "Download Verified Package"
5. **Mobile-first responsive** → Works on phone for field capture

### 6.2 Organization Mode UI Priorities
1. **Role-aware navigation** → Show only permitted actions
2. **Case assignment dashboard** → My cases, team cases, pending reviews
3. **Evidence review queue** → List with bulk actions, tagging
4. **Chain of custody viewer** → Visual timeline of custody events
5. **Report builder** → Generate chain of custody, evidence inventory, audit reports
6. **Production wizard** → Select evidence, apply redactions, package for export

---

## 7. Implementation Milestones

| Milestone | Deliverable | Target |
|-----------|-------------|--------|
| **M1** | Individual Track Phase I1 complete | Week 4 |
| **M2** | Organization RBAC foundation | Week 6 |
| **M3** | Individual Track Phase I2 complete | Week 8 |
| **M4** | Chain of Custody formalization | Week 12 |
| **M5** | Individual Track complete | Week 12 |
| **M6** | Legal workflow (holds, tags, review) | Week 18 |
| **M7** | Organization Track complete | Week 24 |

---

## 8. Risk Mitigation

| Risk | Mitigation |
|------|------------|
| Feature creep | Strict milestone gates, MVP per phase |
| Complexity for individuals | Separate UI tracks, progressive disclosure |
| Data migration | Version migrations with rollback |
| Compliance gaps | Regular review against NIST/HIPAA/EDRM checklists |
| Performance at scale | Benchmark with 10K+ evidence items |

---

## 9. Success Metrics

### Individual Track
- Time to add evidence: < 60 seconds
- Verification success rate: > 99%
- User satisfaction (SUS score): > 80

### Organization Track
- Audit compliance: 100% actions logged
- Chain of custody completeness: 100% transfers documented
- Review throughput: 50+ items/hour
- Export verification: 100% reproducible

---

## 10. Next Steps

1. **Review & prioritize** this roadmap with stakeholders
2. **Prototype Individual Track Phase I1** (weeks 1-2)
3. **Design RBAC schema** for Organization foundation
4. **Create UI mockups** for both tracks
5. **Establish testing framework** for compliance verification

---

*Document generated from deep research synthesis. Sources include NIST SP 800-86, NIST SP 800-61, NIJ Digital Evidence Manual, SWGDE Best Practices, EDRM 2.0, HIPAA Audit Requirements, WITNESS Video as Evidence Guide, and industry practitioner interviews.*
