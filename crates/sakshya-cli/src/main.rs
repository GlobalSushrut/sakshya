//! SĀKSHYA CLI: command-line interface for the evidence kernel.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use sakshya_kernel::{
    commands::{
        AddNoteCommand, AddObjectCommand, AppendContext, CreateCaseCommand,
        CreateVersionCommand, RecordCommunicationCommand, RecordMilestoneCommand,
        RecordReleaseCommand,
    },
    db::Database,
    export::{generate_export, verify_export_pack, ExportProfile},
    object_store::ObjectStore,
    queries::{get_case, get_events_for_case, list_cases},
    snapshot::materialize_snapshot,
    verification::{verify_case, VerificationStatus},
};
use sakshya_types::{ActorId, CaseId, DeviceId, TenantId, Timestamp, VersionId};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "sakshya")]
#[command(about = "SĀKSHYA: Tamper-evident evidence ledger", long_about = None)]
struct Cli {
    /// Path to the database file
    #[arg(short, long, default_value = "sakshya.db")]
    database: PathBuf,

    /// Path to the object store directory
    #[arg(short, long, default_value = "objects")]
    objects: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new database
    Init,

    /// Case management
    Case {
        #[command(subcommand)]
        action: CaseCommands,
    },

    /// Note management
    Note {
        #[command(subcommand)]
        action: NoteCommands,
    },

    /// Object (file) management
    Object {
        #[command(subcommand)]
        action: ObjectCommands,
    },

    /// Verification
    Verify {
        /// Case ID to verify
        #[arg(short, long)]
        case: String,
    },

    /// Show event timeline for a case
    Timeline {
        /// Case ID
        #[arg(short, long)]
        case: String,
    },

    /// Version management
    Version {
        #[command(subcommand)]
        action: VersionCommands,
    },

    /// Export management
    Export {
        #[command(subcommand)]
        action: ExportCommands,
    },

    /// Communication recording
    Communication {
        #[command(subcommand)]
        action: CommunicationCommands,
    },

    /// Milestone recording
    Milestone {
        #[command(subcommand)]
        action: MilestoneCommands,
    },

    /// Snapshot management
    Snapshot {
        #[command(subcommand)]
        action: SnapshotCommands,
    },
}

#[derive(Subcommand)]
enum CaseCommands {
    /// Create a new case
    Create {
        /// Case title
        #[arg(short, long)]
        title: String,

        /// Case category
        #[arg(short, long, default_value = "general")]
        category: String,
    },

    /// List all cases
    List,

    /// Show case details
    Show {
        /// Case ID
        #[arg(short, long)]
        id: String,
    },
}

#[derive(Subcommand)]
enum NoteCommands {
    /// Add a note to a case
    Add {
        /// Case ID
        #[arg(short, long)]
        case: String,

        /// Note title
        #[arg(short, long)]
        title: String,

        /// Note body
        #[arg(short, long)]
        body: String,
    },
}

#[derive(Subcommand)]
enum ObjectCommands {
    /// Add a file to a case
    Add {
        /// Case ID
        #[arg(short, long)]
        case: String,

        /// Path to the file
        #[arg(short, long)]
        file: PathBuf,

        /// MIME type (auto-detected if not provided)
        #[arg(short, long, default_value = "application/octet-stream")]
        mime: String,
    },
}

#[derive(Subcommand)]
enum VersionCommands {
    /// Create a new version (checkpoint)
    Create {
        /// Case ID
        #[arg(short, long)]
        case: String,

        /// Purpose (e.g., draft, review, final)
        #[arg(short, long)]
        purpose: String,

        /// Version message
        #[arg(short, long)]
        message: String,
    },

    /// List versions for a case
    List {
        /// Case ID
        #[arg(short, long)]
        case: String,
    },
}

#[derive(Subcommand)]
enum ExportCommands {
    /// Generate an export pack
    Generate {
        /// Case ID
        #[arg(short, long)]
        case: String,

        /// Export profile (full, events_only, minimal)
        #[arg(short, long, default_value = "full")]
        profile: String,

        /// Output directory
        #[arg(short, long, default_value = "exports")]
        output: PathBuf,
    },

    /// Verify an export pack
    Verify {
        /// Path to the export pack (.zip)
        #[arg(short, long)]
        pack: PathBuf,
    },

    /// Record a release/handoff
    Release {
        /// Case ID
        #[arg(short, long)]
        case: String,

        /// Version ID
        #[arg(short, long)]
        version: String,

        /// Export seal hash
        #[arg(short, long)]
        seal: String,

        /// Recipient (organization/person)
        #[arg(short, long)]
        recipient: String,

        /// Delivery method
        #[arg(short, long)]
        method: String,

        /// Reference (optional: ticket, matter number)
        #[arg(long)]
        reference: Option<String>,
    },
}

#[derive(Subcommand)]
enum CommunicationCommands {
    /// Record a communication
    Add {
        /// Case ID
        #[arg(short, long)]
        case: String,

        /// Channel (email, phone, meeting, etc.)
        #[arg(long)]
        channel: String,

        /// Participants (comma-separated)
        #[arg(short, long)]
        participants: String,

        /// Summary
        #[arg(short, long)]
        summary: String,
    },
}

#[derive(Subcommand)]
enum MilestoneCommands {
    /// Record a milestone
    Add {
        /// Case ID
        #[arg(short, long)]
        case: String,

        /// Milestone title
        #[arg(short, long)]
        title: String,

        /// Outcome
        #[arg(short, long)]
        outcome: String,
    },
}

#[derive(Subcommand)]
enum SnapshotCommands {
    /// Show current case snapshot
    Show {
        /// Case ID
        #[arg(short, long)]
        case: String,
    },
}

fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init => cmd_init(&cli.database, &cli.objects),
        Commands::Case { action } => cmd_case(&cli.database, action),
        Commands::Note { action } => cmd_note(&cli.database, action),
        Commands::Object { action } => cmd_object(&cli.database, &cli.objects, action),
        Commands::Verify { case } => cmd_verify(&cli.database, &cli.objects, &case),
        Commands::Timeline { case } => cmd_timeline(&cli.database, &case),
        Commands::Version { action } => cmd_version(&cli.database, action),
        Commands::Export { action } => cmd_export(&cli.database, &cli.objects, action),
        Commands::Communication { action } => cmd_communication(&cli.database, action),
        Commands::Milestone { action } => cmd_milestone(&cli.database, action),
        Commands::Snapshot { action } => cmd_snapshot(&cli.database, action),
    }
}

fn cmd_init(db_path: &PathBuf, objects_path: &PathBuf) -> Result<()> {
    // Create database
    let mut db = Database::open(db_path).context("Failed to create database")?;

    // Create object store
    ObjectStore::new(objects_path).context("Failed to create object store")?;

    // Create default actor and device for CLI usage
    let tx = db.transaction()?;

    let actor_id = ActorId::new();
    let device_id = DeviceId::new();
    let tenant_id = TenantId::new();

    tx.execute(
        "INSERT INTO actors (actor_id, tenant_id, kind, display_name, created_at)
         VALUES (?, ?, 'human', 'CLI User', datetime('now'))",
        [actor_id.to_string(), tenant_id.to_string()],
    )?;

    tx.execute(
        "INSERT INTO devices (device_id, tenant_id, label, created_at)
         VALUES (?, ?, 'CLI Device', datetime('now'))",
        [device_id.to_string(), tenant_id.to_string()],
    )?;

    tx.commit()?;

    println!("✓ Database initialized: {}", db_path.display());
    println!("✓ Object store created: {}", objects_path.display());
    println!();
    println!("Default identity created:");
    println!("  Tenant:  {}", tenant_id);
    println!("  Actor:   {}", actor_id);
    println!("  Device:  {}", device_id);
    println!();
    println!("Save these IDs for future commands or set environment variables:");
    println!("  export SAKSHYA_TENANT={}", tenant_id);
    println!("  export SAKSHYA_ACTOR={}", actor_id);
    println!("  export SAKSHYA_DEVICE={}", device_id);

    Ok(())
}

fn cmd_case(db_path: &PathBuf, action: CaseCommands) -> Result<()> {
    let mut db = Database::open(db_path).context("Failed to open database")?;
    let ctx = get_context(&db)?;

    match action {
        CaseCommands::Create { title, category } => {
            let tx = db.transaction()?;
            let (case_id, event) = CreateCaseCommand::new(&title, &category)
                .execute(&tx, &ctx)
                .context("Failed to create case")?;
            tx.commit()?;

            println!("✓ Case created");
            println!("  ID:         {}", case_id);
            println!("  Title:      {}", title);
            println!("  Category:   {}", category);
            println!("  Event:      {}", event.event_id);
            println!("  Chain head: {}", event.chain_head_hash.short());
        }

        CaseCommands::List => {
            let cases = list_cases(db.conn(), &ctx.tenant_id)?;

            if cases.is_empty() {
                println!("No cases found.");
            } else {
                println!("{:<30} {:<20} {:<10} {}", "ID", "TITLE", "STATUS", "CREATED");
                println!("{}", "-".repeat(80));
                for case in cases {
                    println!(
                        "{:<30} {:<20} {:<10} {}",
                        case.case_id,
                        truncate(&case.title, 18),
                        case.status,
                        case.created_at
                    );
                }
            }
        }

        CaseCommands::Show { id } => {
            let case_id = CaseId::parse(&id).context("Invalid case ID")?;
            let case = get_case(db.conn(), &case_id)?;

            println!("Case: {}", case.case_id);
            println!("  Title:      {}", case.title);
            println!("  Category:   {}", case.category);
            println!("  Status:     {}", case.status);
            println!("  Created:    {}", case.created_at);
            println!("  Created by: {}", case.created_by);

            let events = get_events_for_case(db.conn(), &case_id)?;
            println!("  Events:     {}", events.len());

            if let Some(last) = events.last() {
                println!("  Chain head: {}", last.chain_head_hash.short());
            }
        }
    }

    Ok(())
}

fn cmd_note(db_path: &PathBuf, action: NoteCommands) -> Result<()> {
    let mut db = Database::open(db_path).context("Failed to open database")?;
    let ctx = get_context(&db)?;

    match action {
        NoteCommands::Add { case, title, body } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;

            let tx = db.transaction()?;
            let event = AddNoteCommand::new(case_id, &title, &body)
                .execute(&tx, &ctx)
                .context("Failed to add note")?;
            tx.commit()?;

            println!("✓ Note added");
            println!("  Event:      {}", event.event_id);
            println!("  Title:      {}", title);
            println!("  Chain head: {}", event.chain_head_hash.short());
        }
    }

    Ok(())
}

fn cmd_object(db_path: &PathBuf, objects_path: &PathBuf, action: ObjectCommands) -> Result<()> {
    let mut db = Database::open(db_path).context("Failed to open database")?;
    let object_store = ObjectStore::new(objects_path).context("Failed to open object store")?;
    let ctx = get_context(&db)?;

    match action {
        ObjectCommands::Add { case, file, mime } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;

            let cmd = AddObjectCommand::from_file(case_id, &file, &mime)
                .context("Failed to read file")?;

            let tx = db.transaction()?;
            let (object_id, event) = cmd
                .execute(&tx, &ctx, &object_store)
                .context("Failed to add object")?;
            tx.commit()?;

            println!("✓ Object added");
            println!("  Object ID:  {}", object_id);
            println!("  File:       {}", file.display());
            println!("  Event:      {}", event.event_id);
            println!("  Chain head: {}", event.chain_head_hash.short());

            if let sakshya_types::event::EventPayload::ObjectAdded { content_hash, byte_size, .. } = &event.payload {
                println!("  Hash:       {}", content_hash.short());
                println!("  Size:       {} bytes", byte_size);
            }
        }
    }

    Ok(())
}

fn cmd_verify(db_path: &PathBuf, objects_path: &PathBuf, case: &str) -> Result<()> {
    let db = Database::open(db_path).context("Failed to open database")?;
    let object_store = ObjectStore::new(objects_path).context("Failed to open object store")?;

    let case_id = CaseId::parse(case).context("Invalid case ID")?;

    println!("Verifying case {}...", case_id);
    println!();

    let report = verify_case(db.conn(), &case_id, Some(&object_store), &|_| None)?;

    match report.status {
        VerificationStatus::Ok => {
            println!("✓ VERIFICATION PASSED");
        }
        VerificationStatus::Broken => {
            println!("✗ VERIFICATION FAILED");
            if let Some(err) = &report.first_error {
                println!("  First error: {}", err);
            }
        }
    }

    println!();
    println!("Summary:");
    println!("  Events verified:  {}", report.events_verified);
    println!("  Objects verified: {}", report.objects_verified);
    println!();
    println!("Checks:");
    for check in &report.checks {
        let status = if check.passed { "✓" } else { "✗" };
        print!("  {} {}", status, check.name);
        if let Some(details) = &check.details {
            print!(" - {}", details);
        }
        println!();
    }

    Ok(())
}

fn cmd_timeline(db_path: &PathBuf, case: &str) -> Result<()> {
    let db = Database::open(db_path).context("Failed to open database")?;

    let case_id = CaseId::parse(case).context("Invalid case ID")?;
    let events = get_events_for_case(db.conn(), &case_id)?;

    if events.is_empty() {
        println!("No events found for case {}", case_id);
        return Ok(());
    }

    println!("Timeline for case {}", case_id);
    println!("{}", "=".repeat(60));

    for event in events {
        println!();
        println!("[{}] {}", event.recorded_at, event.event_type);
        println!("  Event:      {}", event.event_id);
        println!("  Actor:      {}", event.actor_id);
        println!("  Hash:       {}", event.event_hash.short());
        println!("  Chain head: {}", event.chain_head_hash.short());

        if event.signature.is_some() {
            println!("  Signed:     ✓");
        } else {
            println!("  Signed:     ✗ (unsigned)");
        }

        // Show payload summary
        match &event.payload {
            sakshya_types::event::EventPayload::CaseCreated { title, category, status } => {
                println!("  → Created case '{}' ({}, {})", title, category, status);
            }
            sakshya_types::event::EventPayload::NoteAdded { title, .. } => {
                println!("  → Added note '{}'", title);
            }
            sakshya_types::event::EventPayload::ObjectAdded { canonical_name, byte_size, .. } => {
                println!("  → Added object '{}' ({} bytes)", canonical_name, byte_size);
            }
            sakshya_types::event::EventPayload::NoteCorrected { title, correction_reason, .. } => {
                println!("  → Corrected note '{}': {}", title, correction_reason);
            }
            _ => {
                println!("  → {}", event.event_type);
            }
        }
    }

    Ok(())
}

/// Get the append context from environment or database defaults.
fn get_context(db: &Database) -> Result<AppendContext> {
    // Try environment variables first
    let tenant_id = std::env::var("SAKSHYA_TENANT")
        .ok()
        .and_then(|s| TenantId::parse(&s).ok());
    let actor_id = std::env::var("SAKSHYA_ACTOR")
        .ok()
        .and_then(|s| ActorId::parse(&s).ok());
    let device_id = std::env::var("SAKSHYA_DEVICE")
        .ok()
        .and_then(|s| DeviceId::parse(&s).ok());

    // If not in env, get from database (first actor/device)
    let (tenant_id, actor_id, device_id) = match (tenant_id, actor_id, device_id) {
        (Some(t), Some(a), Some(d)) => (t, a, d),
        _ => {
            let row: (String, String) = db.conn().query_row(
                "SELECT actor_id, tenant_id FROM actors LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            ).context("No actors found. Run 'sakshya init' first.")?;

            let actor_id = ActorId::parse(&row.0).context("Invalid actor ID in database")?;
            let tenant_id = TenantId::parse(&row.1).context("Invalid tenant ID in database")?;

            let device_id_str: String = db.conn().query_row(
                "SELECT device_id FROM devices WHERE tenant_id = ? LIMIT 1",
                [tenant_id.to_string()],
                |row| row.get(0),
            ).context("No devices found. Run 'sakshya init' first.")?;

            let device_id = DeviceId::parse(&device_id_str).context("Invalid device ID in database")?;

            (tenant_id, actor_id, device_id)
        }
    };

    Ok(AppendContext {
        tenant_id,
        actor_id,
        device_id,
        signing_key: None,
    })
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max - 1])
    }
}

fn cmd_version(db_path: &PathBuf, action: VersionCommands) -> Result<()> {
    let mut db = Database::open(db_path).context("Failed to open database")?;
    let ctx = get_context(&db)?;

    match action {
        VersionCommands::Create { case, purpose, message } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;

            let tx = db.transaction()?;
            let (version_id, _event, snapshot_hash) = CreateVersionCommand::new(case_id, &purpose, &message)
                .execute(&tx, &ctx)
                .context("Failed to create version")?;
            tx.commit()?;

            println!("✓ Version created");
            println!("  Version ID:    {}", version_id);
            println!("  Purpose:       {}", purpose);
            println!("  Message:       {}", message);
            println!("  Snapshot hash: {}", snapshot_hash.short());
        }

        VersionCommands::List { case } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;

            let mut stmt = db.conn().prepare(
                "SELECT version_id, purpose, message, recorded_at, snapshot_hash
                 FROM case_versions WHERE case_id = ? ORDER BY recorded_at DESC"
            )?;

            let rows = stmt.query_map([case_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Vec<u8>>(4)?,
                ))
            })?;

            println!("{:<30} {:<12} {:<30} {}", "VERSION", "PURPOSE", "MESSAGE", "CREATED");
            println!("{}", "-".repeat(90));

            for row in rows {
                let (vid, purpose, message, created, _hash) = row?;
                println!("{:<30} {:<12} {:<30} {}", vid, purpose, truncate(&message, 28), created);
            }
        }
    }

    Ok(())
}

fn cmd_export(db_path: &PathBuf, objects_path: &PathBuf, action: ExportCommands) -> Result<()> {
    let db = Database::open(db_path).context("Failed to open database")?;
    let object_store = ObjectStore::new(objects_path).context("Failed to open object store")?;

    match action {
        ExportCommands::Generate { case, profile, output } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;
            let profile: ExportProfile = profile.parse().context("Invalid export profile")?;

            println!("Generating export pack...");

            let result = generate_export(
                db.conn(),
                &object_store,
                &case_id,
                None,
                profile,
                &output,
            ).context("Failed to generate export")?;

            println!("✓ Export generated");
            println!("  Output:   {}", result.output_path.display());
            println!("  Seal:     {}", result.seal_hash);
            println!("  Events:   {}", result.manifest.event_count);
            println!("  Objects:  {}", result.manifest.object_count);
            println!();
            println!("Use this seal hash when recording a release/handoff.");
        }

        ExportCommands::Verify { pack } => {
            println!("Verifying export pack: {}", pack.display());
            println!();

            let manifest = verify_export_pack(&pack).context("Export verification failed")?;

            println!("✓ EXPORT PACK VERIFIED");
            println!();
            println!("Manifest:");
            println!("  Case ID:      {}", manifest.case_id);
            println!("  Profile:      {}", manifest.profile);
            println!("  Events:       {}", manifest.event_count);
            println!("  Objects:      {}", manifest.object_count);
            println!("  Seal:         {}", manifest.seal_hash);
            println!("  Chain head:   {}", manifest.chain_head_hash.short());
            println!("  Exported at:  {}", manifest.exported_at);
        }

        ExportCommands::Release { case, version, seal, recipient, method, reference } => {
            let mut db = Database::open(db_path).context("Failed to open database")?;
            let ctx = get_context(&db)?;

            let case_id = CaseId::parse(&case).context("Invalid case ID")?;
            let version_id = VersionId::parse(&version).context("Invalid version ID")?;
            let seal_hash = sakshya_types::crypto::Blake3Hash::from_hex(&seal)
                .context("Invalid seal hash")?;

            let tx = db.transaction()?;
            let cmd = RecordReleaseCommand::new(case_id, version_id, seal_hash, &recipient, &method);
            let cmd = if let Some(ref r) = reference {
                cmd.with_reference(r)
            } else {
                cmd
            };
            let (release_id, _event) = cmd.execute(&tx, &ctx).context("Failed to record release")?;
            tx.commit()?;

            println!("✓ Release recorded");
            println!("  Release ID: {}", release_id);
            println!("  Recipient:  {}", recipient);
            println!("  Method:     {}", method);
            println!("  Seal:       {}", seal);
            if let Some(r) = reference {
                println!("  Reference:  {}", r);
            }
        }
    }

    Ok(())
}

fn cmd_communication(db_path: &PathBuf, action: CommunicationCommands) -> Result<()> {
    let mut db = Database::open(db_path).context("Failed to open database")?;
    let ctx = get_context(&db)?;

    match action {
        CommunicationCommands::Add { case, channel, participants, summary } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;
            let participants: Vec<String> = participants.split(',').map(|s| s.trim().to_string()).collect();

            let tx = db.transaction()?;
            let event = RecordCommunicationCommand::new(
                case_id,
                &channel,
                participants.clone(),
                &summary,
                Timestamp::now(),
            )
            .execute(&tx, &ctx)
            .context("Failed to record communication")?;
            tx.commit()?;

            println!("✓ Communication recorded");
            println!("  Event:        {}", event.event_id);
            println!("  Channel:      {}", channel);
            println!("  Participants: {}", participants.join(", "));
            println!("  Chain head:   {}", event.chain_head_hash.short());
        }
    }

    Ok(())
}

fn cmd_milestone(db_path: &PathBuf, action: MilestoneCommands) -> Result<()> {
    let mut db = Database::open(db_path).context("Failed to open database")?;
    let ctx = get_context(&db)?;

    match action {
        MilestoneCommands::Add { case, title, outcome } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;

            let tx = db.transaction()?;
            let event = RecordMilestoneCommand::new(case_id, &title, &outcome)
                .execute(&tx, &ctx)
                .context("Failed to record milestone")?;
            tx.commit()?;

            println!("✓ Milestone recorded");
            println!("  Event:      {}", event.event_id);
            println!("  Title:      {}", title);
            println!("  Outcome:    {}", outcome);
            println!("  Chain head: {}", event.chain_head_hash.short());
        }
    }

    Ok(())
}

fn cmd_snapshot(db_path: &PathBuf, action: SnapshotCommands) -> Result<()> {
    let db = Database::open(db_path).context("Failed to open database")?;

    match action {
        SnapshotCommands::Show { case } => {
            let case_id = CaseId::parse(&case).context("Invalid case ID")?;

            let snapshot = materialize_snapshot(db.conn(), &case_id)
                .context("Failed to materialize snapshot")?;

            println!("Case Snapshot: {}", snapshot.case_id);
            println!("{}", "=".repeat(60));
            println!();
            println!("Title:      {}", snapshot.title);
            println!("Category:   {}", snapshot.category);
            println!("Status:     {}", snapshot.status);
            println!("Events:     {}", snapshot.event_count);
            println!("Chain head: {}", snapshot.chain_head_hash.short());
            println!();

            if !snapshot.notes.is_empty() {
                println!("Notes ({}):", snapshot.notes.len());
                for note in &snapshot.notes {
                    let corrected = if note.corrected_by.is_some() { " [CORRECTED]" } else { "" };
                    println!("  • {}{}", note.title, corrected);
                }
                println!();
            }

            if !snapshot.objects.is_empty() {
                println!("Objects ({}):", snapshot.objects.len());
                for obj in &snapshot.objects {
                    let replaced = if obj.replaced_by.is_some() { " [REPLACED]" } else { "" };
                    println!("  • {} ({} bytes){}", obj.canonical_name, obj.byte_size, replaced);
                }
                println!();
            }

            if !snapshot.communications.is_empty() {
                println!("Communications ({}):", snapshot.communications.len());
                for comm in &snapshot.communications {
                    println!("  • [{}] {}", comm.channel, truncate(&comm.summary, 40));
                }
                println!();
            }

            if !snapshot.milestones.is_empty() {
                println!("Milestones ({}):", snapshot.milestones.len());
                for ms in &snapshot.milestones {
                    println!("  • {}: {}", ms.title, truncate(&ms.outcome, 40));
                }
            }
        }
    }

    Ok(())
}
