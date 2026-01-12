# SĀKSHYA Use Cases Guide

## Who Can Use SĀKSHYA and How

SĀKSHYA is designed to be used by anyone who needs to maintain tamper-evident records. This guide explains how different professionals can benefit from it.

---

## 🧑‍⚖️ For Lawyers & Legal Professionals

### What Problem Does It Solve?
When presenting evidence in court, you need to prove:
1. The evidence hasn't been tampered with
2. You know exactly when each piece was collected
3. Who handled it and when (chain of custody)
4. The evidence you're presenting is identical to what was originally collected

### How Lawyers Use It

**Step 1: Create a Case for Each Matter**
```
sakshya case create --title "Smith v. Johnson Contract Dispute" --category litigation
```
This creates a secure container for all evidence related to this matter.

**Step 2: Add Evidence and Notes**
```
sakshya note add --case cas_XXXX --title "Client Interview" --body "Met with client on Jan 5..."
sakshya object add --case cas_XXXX --file contract_signed.pdf
sakshya object add --case cas_XXXX --file email_thread.eml
```
Every document gets a unique cryptographic fingerprint (hash) that proves it hasn't changed.

**Step 3: Record Communications**
```
sakshya communication add --case cas_XXXX --channel phone \
  --participants "John Smith (client), Jane Doe (opposing counsel)" \
  --summary "Discussed settlement terms"
```

**Step 4: Create Version for Court Submission**
```
sakshya version create --case cas_XXXX --purpose court_filing \
  --message "Evidence package for motion hearing"
```

**Step 5: Generate Verifiable Export**
```
sakshya export generate --case cas_XXXX --profile full --output court_submission/
```
This creates a ZIP file with a **seal hash** - a unique fingerprint of the entire package.

**Step 6: Record Handoff**
```
sakshya export release --case cas_XXXX --version ver_XXXX \
  --seal abc123... --recipient "Court Clerk, District Court" \
  --method hand_delivery --reference "Case No. 2024-CV-1234"
```

### Benefits for Lawyers
| Benefit | How It Helps |
|---------|--------------|
| **Admissibility** | Cryptographic proof that evidence wasn't altered |
| **Chain of Custody** | Complete audit trail of who touched what, when |
| **Discovery Compliance** | Easily produce verified evidence packages |
| **Client Trust** | Show clients their case is handled with integrity |
| **Malpractice Protection** | Prove you handled evidence properly |

---

## 🧮 For Accountants & Auditors

### What Problem Does It Solve?
- Need to prove financial records weren't altered after the fact
- Regulatory requirements for audit trails
- Client disputes about what was reported when
- SOX compliance and internal controls documentation

### How Accountants Use It

**For Tax Preparation:**
```
sakshya case create --title "ABC Corp Tax Return 2024" --category tax_preparation

# Add source documents
sakshya object add --case cas_XXXX --file w2_forms.pdf
sakshya object add --case cas_XXXX --file bank_statements.pdf
sakshya object add --case cas_XXXX --file receipts_q1.pdf

# Record your analysis
sakshya note add --case cas_XXXX --title "Deduction Analysis" \
  --body "Reviewed business expenses. $45,000 qualifies under Section 179..."

# Record client communications
sakshya communication add --case cas_XXXX --channel email \
  --participants "client@abc.com" --summary "Confirmed equipment purchase dates"

# Create version when filing
sakshya version create --case cas_XXXX --purpose filed \
  --message "Tax return filed with IRS"
```

**For Audits:**
```
sakshya case create --title "XYZ Inc Annual Audit 2024" --category audit

# Add working papers
sakshya object add --case cas_XXXX --file audit_workpapers.xlsx
sakshya object add --case cas_XXXX --file bank_confirmations.pdf

# Record findings
sakshya milestone add --case cas_XXXX --title "Material Weakness Found" \
  --outcome "Inadequate segregation of duties in AP department"

# Generate report for client
sakshya export generate --case cas_XXXX --profile full
```

### Benefits for Accountants
| Benefit | How It Helps |
|---------|--------------|
| **Audit Defense** | Prove what documents you had when you made decisions |
| **Regulatory Compliance** | SOX, PCAOB audit trail requirements |
| **Client Disputes** | Prove what information client provided |
| **Professional Liability** | Document your due diligence |
| **Retention Requirements** | Organized, verifiable record keeping |

---

## 👨‍👩‍👧‍👦 For Non-Technical Users (HR, Managers, Small Business)

### What Problem Does It Solve?
- Need to document incidents but don't trust "just saving files"
- Want proof that records weren't changed after the fact
- Need to share verified information with lawyers or regulators

### How Non-Technical Users Use It

**The Simple Workflow:**

1. **Start the program** (IT can set this up once)
2. **Create a case** with a simple name
3. **Add notes** describing what happened
4. **Attach files** (drag and drop or specify path)
5. **Export** when you need to share with someone

**Example: HR Documenting Employee Issue**
```
# Create case for the situation
sakshya case create --title "Performance Issue - John Doe" --category hr

# Document each incident as it happens
sakshya note add --case cas_XXXX --title "Late Arrival Jan 5" \
  --body "Employee arrived 2 hours late. Verbal warning given."

sakshya note add --case cas_XXXX --title "Missed Deadline Jan 10" \
  --body "Failed to submit quarterly report. Written warning issued."

# Attach the written warning
sakshya object add --case cas_XXXX --file written_warning_signed.pdf

# When legal gets involved, export everything
sakshya export generate --case cas_XXXX --profile full
```

**Example: Small Business Owner**
```
# Document a customer dispute
sakshya case create --title "Customer Complaint - Order #12345" --category dispute

sakshya note add --case cas_XXXX --title "Initial Complaint" \
  --body "Customer claims product arrived damaged"

sakshya object add --case cas_XXXX --file delivery_photo.jpg
sakshya object add --case cas_XXXX --file shipping_receipt.pdf

sakshya communication add --case cas_XXXX --channel phone \
  --participants "Customer Jane Smith" --summary "Offered replacement, customer refused"
```

### Benefits for Non-Technical Users
| Benefit | How It Helps |
|---------|--------------|
| **Peace of Mind** | Know your records can't be questioned |
| **Simple to Use** | Just add notes and files like any other app |
| **Legal Protection** | If it goes to court, your records are solid |
| **No Special Training** | Basic commands, clear output |
| **Works Offline** | No cloud, no internet needed |

---

## 👨‍💻 For Engineers & Technical Teams

### What Problem Does It Solve?
- Incident response documentation
- Security breach investigations
- Compliance audits (SOC 2, ISO 27001)
- Root cause analysis with verifiable timeline

### How Engineers Use It

**Security Incident Response:**
```bash
# Initialize for your team
sakshya init --database /secure/incidents.db --objects /secure/evidence

# Create incident case
sakshya case create --title "SEC-2024-001: Unauthorized Access" --category security_incident

# Document timeline as you investigate
sakshya note add --case cas_XXXX --title "Detection" \
  --body "SIEM alert triggered at 14:32 UTC. Anomalous login from IP 192.168.1.100"

# Preserve evidence
sakshya object add --case cas_XXXX --file auth_logs_20240105.json --mime application/json
sakshya object add --case cas_XXXX --file memory_dump.raw --mime application/octet-stream
sakshya object add --case cas_XXXX --file network_capture.pcap

# Record key findings
sakshya milestone add --case cas_XXXX --title "Root Cause Identified" \
  --outcome "Compromised service account via phishing email to admin@company.com"

# Record remediation
sakshya note add --case cas_XXXX --title "Remediation Actions" \
  --body "1. Rotated all service account credentials\n2. Blocked malicious IP\n3. Enabled MFA"

# Verify integrity before reporting
sakshya verify --case cas_XXXX

# Generate report for management/legal
sakshya export generate --case cas_XXXX --profile full --output /reports/
```

**Integration with Scripts:**
```bash
#!/bin/bash
# Automated evidence collection script

CASE_ID="cas_01XXXX"
EVIDENCE_DIR="/tmp/evidence"

# Collect system state
journalctl --since "1 hour ago" > $EVIDENCE_DIR/system_logs.txt
ps aux > $EVIDENCE_DIR/processes.txt
netstat -tulpn > $EVIDENCE_DIR/network.txt

# Add to SĀKSHYA
for file in $EVIDENCE_DIR/*; do
    sakshya object add --case $CASE_ID --file "$file" --mime text/plain
done

sakshya note add --case $CASE_ID --title "Automated Collection $(date)" \
  --body "System state captured via automated script"
```

### Benefits for Engineers
| Benefit | How It Helps |
|---------|--------------|
| **Incident Response** | Tamper-evident timeline for breach investigations |
| **Compliance** | SOC 2, ISO 27001, PCI-DSS audit trail |
| **Automation** | CLI integrates with scripts and pipelines |
| **Reproducibility** | Deterministic exports for peer review |
| **Legal Hold** | Preserve evidence for potential litigation |

---

## 👨‍⚕️ For Doctors & Healthcare Professionals

### What Problem Does It Solve?
- Medical malpractice defense documentation
- Clinical trial evidence preservation
- Patient complaint investigations
- Regulatory compliance (HIPAA audit trails)

### How Healthcare Professionals Use It

**Medical Incident Documentation:**
```
# Document a patient safety event
sakshya case create --title "PSE-2024-015: Medication Error" --category patient_safety

# Timeline of events
sakshya note add --case cas_XXXX --title "Incident Report" \
  --body "Patient received 10mg instead of 1mg. Discovered during shift change at 18:00"

sakshya note add --case cas_XXXX --title "Immediate Response" \
  --body "Patient monitored. Vitals stable. Attending physician notified."

# Attach relevant documents (de-identified as needed)
sakshya object add --case cas_XXXX --file incident_report_form.pdf
sakshya object add --case cas_XXXX --file medication_order_screenshot.png

# Record communications
sakshya communication add --case cas_XXXX --channel meeting \
  --participants "Dr. Smith, Nurse Jones, Risk Management" \
  --summary "Root cause analysis meeting. Identified similar drug names as contributing factor."

# Record outcome
sakshya milestone add --case cas_XXXX --title "Corrective Action Implemented" \
  --outcome "Tall-man lettering added to medication labels. Staff re-trained."
```

**Clinical Research:**
```
# Document clinical trial data collection
sakshya case create --title "Trial XYZ-2024: Phase 2 Data" --category clinical_trial

# Add data files with integrity verification
sakshya object add --case cas_XXXX --file patient_data_week1.csv
sakshya object add --case cas_XXXX --file lab_results_batch1.xlsx

# Document protocol deviations
sakshya note add --case cas_XXXX --title "Protocol Deviation #3" \
  --body "Patient 007 missed Day 14 visit. Rescheduled to Day 16 per PI approval."

# Create version for regulatory submission
sakshya version create --case cas_XXXX --purpose fda_submission \
  --message "Data package for FDA interim analysis"
```

### Benefits for Healthcare
| Benefit | How It Helps |
|---------|--------------|
| **Malpractice Defense** | Prove what was documented when |
| **Regulatory Compliance** | HIPAA, FDA, Joint Commission audit trails |
| **Quality Improvement** | Verifiable incident tracking |
| **Research Integrity** | Tamper-evident clinical trial data |
| **Peer Review** | Documented decision-making process |

---

## 🔍 For Investigators (Police, Private, Corporate)

### What Problem Does It Solve?
- Chain of custody for physical and digital evidence
- Court-admissible documentation
- Multi-investigator collaboration with audit trail
- Defense against evidence tampering accusations

### How Investigators Use It

**Criminal Investigation:**
```
# Create case
sakshya case create --title "Case 2024-0542: Burglary Investigation" --category criminal

# Document scene processing
sakshya note add --case cas_XXXX --title "Scene Arrival" \
  --body "Arrived at 123 Main St at 09:45. Scene secured by Officer Johnson."

# Add evidence photos
sakshya object add --case cas_XXXX --file scene_photo_001.jpg
sakshya object add --case cas_XXXX --file scene_photo_002.jpg
sakshya object add --case cas_XXXX --file fingerprint_lift_001.jpg

# Document evidence collection
sakshya note add --case cas_XXXX --title "Evidence Item #1" \
  --body "Crowbar recovered from bushes. Bagged and tagged. Sent to lab."

# Record interviews
sakshya communication add --case cas_XXXX --channel interview \
  --participants "Witness: Mary Johnson (neighbor)" \
  --summary "Saw white van parked outside at approximately 02:00"

# Record lab results
sakshya milestone add --case cas_XXXX --title "Fingerprint Match" \
  --outcome "Latent print from crowbar matched to John Doe (DOB 1985-03-15)"

# Generate evidence package for prosecutor
sakshya export generate --case cas_XXXX --profile full --output prosecutor_package/
sakshya export release --case cas_XXXX --version ver_XXXX \
  --seal abc123... --recipient "District Attorney Office" \
  --method secure_courier --reference "DA Case 2024-1234"
```

**Corporate Fraud Investigation:**
```
sakshya case create --title "Internal Investigation: Expense Fraud" --category fraud

# Document findings
sakshya note add --case cas_XXXX --title "Initial Allegation" \
  --body "Anonymous tip received via ethics hotline regarding VP of Sales expense reports"

# Preserve evidence
sakshya object add --case cas_XXXX --file expense_reports_2023.xlsx
sakshya object add --case cas_XXXX --file receipt_analysis.pdf
sakshya object add --case cas_XXXX --file email_export_subject.pst

# Record interviews
sakshya communication add --case cas_XXXX --channel interview \
  --participants "Subject: VP of Sales" \
  --summary "Subject denied allegations. Claimed all expenses were legitimate."

# Final report
sakshya milestone add --case cas_XXXX --title "Investigation Conclusion" \
  --outcome "Substantiated. $47,000 in fraudulent expenses identified."

# Package for legal
sakshya export generate --case cas_XXXX --profile full
```

### Benefits for Investigators
| Benefit | How It Helps |
|---------|--------------|
| **Court Admissibility** | Cryptographic proof of evidence integrity |
| **Chain of Custody** | Every touch point documented |
| **Defense Against Challenges** | Prove evidence wasn't planted or altered |
| **Multi-Investigator** | Clear audit trail of who did what |
| **Case Handoff** | Verified transfer to prosecutors/attorneys |

---

## 🤖 For AI Agents & Automated Systems

### What Problem Does It Solve?
- AI systems need verifiable audit trails
- Automated decisions must be explainable and traceable
- AI-generated content needs provenance tracking
- Compliance with AI regulations (EU AI Act, etc.)

### How AI Agents Use It

**AI Agent Integration (Programmatic):**
```python
import subprocess
import json

class SakshyaAgent:
    def __init__(self, db_path, objects_path):
        self.db = db_path
        self.objects = objects_path
    
    def create_case(self, title, category):
        result = subprocess.run([
            'sakshya', '--database', self.db, '--objects', self.objects,
            'case', 'create', '--title', title, '--category', category
        ], capture_output=True, text=True)
        # Parse case ID from output
        return self._parse_case_id(result.stdout)
    
    def log_decision(self, case_id, title, reasoning):
        """Log an AI decision with full reasoning chain"""
        subprocess.run([
            'sakshya', '--database', self.db, '--objects', self.objects,
            'note', 'add', '--case', case_id,
            '--title', title,
            '--body', reasoning
        ])
    
    def attach_evidence(self, case_id, filepath, mime_type):
        """Attach supporting data/model outputs"""
        subprocess.run([
            'sakshya', '--database', self.db, '--objects', self.objects,
            'object', 'add', '--case', case_id,
            '--file', filepath, '--mime', mime_type
        ])

# Example: AI Fraud Detection Agent
agent = SakshyaAgent('/data/ai_audit.db', '/data/ai_evidence')

# Create audit case for this analysis run
case_id = agent.create_case(
    "AI Fraud Analysis Run 2024-01-10",
    "ai_audit"
)

# Log the decision process
agent.log_decision(case_id, "Model Input", 
    "Analyzed 10,000 transactions from 2024-01-09. "
    "Model version: fraud_detector_v2.3.1. "
    "Threshold: 0.85 confidence."
)

# Attach the data analyzed
agent.attach_evidence(case_id, "/tmp/transactions.csv", "text/csv")

# Log findings
agent.log_decision(case_id, "Flagged Transactions",
    "47 transactions flagged for review:\n"
    "- 23 high confidence (>0.95)\n"
    "- 24 medium confidence (0.85-0.95)\n"
    "Top features: unusual_amount, new_merchant, velocity"
)

# Attach model explanation
agent.attach_evidence(case_id, "/tmp/shap_explanations.json", "application/json")
```

**AI Content Provenance:**
```
# AI generates a report
sakshya case create --title "AI Generated Report: Q4 Analysis" --category ai_content

# Log the generation parameters
sakshya note add --case cas_XXXX --title "Generation Parameters" \
  --body "Model: GPT-4. Prompt: 'Analyze Q4 sales data...'. Temperature: 0.3"

# Attach the input data
sakshya object add --case cas_XXXX --file input_data.csv

# Attach the generated output
sakshya object add --case cas_XXXX --file generated_report.pdf

# Log human review
sakshya note add --case cas_XXXX --title "Human Review" \
  --body "Reviewed by John Smith. Approved with minor edits to section 3."

# Create verified version
sakshya version create --case cas_XXXX --purpose approved \
  --message "Human-reviewed and approved for distribution"
```

**Autonomous Agent Audit Trail:**
```
# Agent creates case for its session
sakshya case create --title "Agent Session 2024-01-10-14:32" --category agent_session

# Log each action taken
sakshya note add --case cas_XXXX --title "Action: Web Search" \
  --body "Query: 'latest security vulnerabilities'. Results: 15 articles retrieved."

sakshya note add --case cas_XXXX --title "Action: Code Analysis" \
  --body "Analyzed repository X. Found 3 potential issues."

sakshya note add --case cas_XXXX --title "Action: Recommendation" \
  --body "Recommended patching CVE-2024-1234. Confidence: 0.92. Reasoning: ..."

# Attach supporting evidence
sakshya object add --case cas_XXXX --file analysis_output.json

# Final summary
sakshya milestone add --case cas_XXXX --title "Session Complete" \
  --outcome "5 actions taken. 2 recommendations made. 0 errors."
```

### Benefits for AI Agents
| Benefit | How It Helps |
|---------|--------------|
| **Explainability** | Full audit trail of AI decision-making |
| **Regulatory Compliance** | EU AI Act, FDA AI/ML guidelines |
| **Debugging** | Trace back to see what went wrong |
| **Accountability** | Prove AI behavior was appropriate |
| **Provenance** | Track AI-generated content origin |
| **Human Oversight** | Document human review of AI outputs |
| **Reproducibility** | Recreate conditions that led to decisions |

---

## Summary: Benefits by User Type

| User Type | Primary Benefit | Key Feature |
|-----------|-----------------|-------------|
| **Lawyers** | Court admissibility | Verifiable exports |
| **Accountants** | Audit defense | Complete documentation |
| **Non-Technical** | Peace of mind | Simple workflow |
| **Engineers** | Incident response | CLI automation |
| **Doctors** | Malpractice defense | Timeline integrity |
| **Investigators** | Chain of custody | Evidence tracking |
| **AI Agents** | Explainability | Audit trails |

---

## Getting Started

No matter your profession, the basic workflow is the same:

1. **Initialize** → `sakshya init`
2. **Create Case** → `sakshya case create --title "..." --category ...`
3. **Add Content** → Notes, files, communications, milestones
4. **Verify** → `sakshya verify --case cas_XXXX`
5. **Export** → `sakshya export generate --case cas_XXXX`
6. **Share** → Give the ZIP file to whoever needs it

The cryptographic magic happens automatically in the background. You just focus on documenting your work.
