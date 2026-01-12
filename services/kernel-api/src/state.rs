//! Application state for the kernel API.

use sakshya_kernel::{db::Database, object_store::ObjectStore};
use sakshya_types::{ActorId, DeviceId, TenantId};
use std::path::PathBuf;
use std::sync::Mutex;

/// Shared application state.
pub struct AppState {
    /// Database connection (protected by mutex for SQLite single-writer).
    pub db: Mutex<Database>,
    /// Object store for file content.
    pub object_store: ObjectStore,
    /// Default tenant ID (from env or generated).
    pub tenant_id: TenantId,
    /// Default actor ID (from env or generated).
    pub actor_id: ActorId,
    /// Default device ID (from env or generated).
    pub device_id: DeviceId,
}

impl AppState {
    /// Create state from environment variables.
    ///
    /// Environment variables:
    /// - `SAKSHYA_DB_PATH`: Path to SQLite database (default: `./sakshya.db`)
    /// - `SAKSHYA_OBJECTS_PATH`: Path to object store (default: `./objects`)
    /// - `SAKSHYA_TENANT`: Tenant ID (default: generated)
    /// - `SAKSHYA_ACTOR`: Actor ID (default: generated)
    /// - `SAKSHYA_DEVICE`: Device ID (default: generated)
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let db_path = std::env::var("SAKSHYA_DB_PATH")
            .unwrap_or_else(|_| "./sakshya.db".to_string());
        let objects_path = std::env::var("SAKSHYA_OBJECTS_PATH")
            .unwrap_or_else(|_| "./objects".to_string());

        let tenant_id = std::env::var("SAKSHYA_TENANT")
            .ok()
            .and_then(|s| TenantId::parse(&s).ok())
            .unwrap_or_else(TenantId::new);

        let actor_id = std::env::var("SAKSHYA_ACTOR")
            .ok()
            .and_then(|s| ActorId::parse(&s).ok())
            .unwrap_or_else(ActorId::new);

        let device_id = std::env::var("SAKSHYA_DEVICE")
            .ok()
            .and_then(|s| DeviceId::parse(&s).ok())
            .unwrap_or_else(DeviceId::new);

        let db = Database::open(&db_path)?;
        let object_store = ObjectStore::new(PathBuf::from(&objects_path))?;

        // Ensure actor and device exist in database
        Self::ensure_actor_device(&db, &tenant_id, &actor_id, &device_id)?;

        Ok(Self {
            db: Mutex::new(db),
            object_store,
            tenant_id,
            actor_id,
            device_id,
        })
    }

    fn ensure_actor_device(
        db: &Database,
        tenant_id: &TenantId,
        actor_id: &ActorId,
        device_id: &DeviceId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = db.conn();

        // Check if actor exists, create if not
        let actor_exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM actors WHERE actor_id = ?)",
            [actor_id.to_string()],
            |row| row.get(0),
        )?;

        if !actor_exists {
            conn.execute(
                "INSERT INTO actors (actor_id, tenant_id, kind, display_name, created_at) 
                 VALUES (?, ?, 'human', 'Default User', datetime('now'))",
                [actor_id.to_string(), tenant_id.to_string()],
            )?;
        }

        // Check if device exists, create if not
        let device_exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM devices WHERE device_id = ?)",
            [device_id.to_string()],
            |row| row.get(0),
        )?;

        if !device_exists {
            conn.execute(
                "INSERT INTO devices (device_id, tenant_id, label, created_at) 
                 VALUES (?, ?, 'Default Device', datetime('now'))",
                [device_id.to_string(), tenant_id.to_string()],
            )?;
        }

        Ok(())
    }

    /// Get append context for kernel commands.
    pub fn append_context(&self) -> sakshya_kernel::commands::AppendContext {
        sakshya_kernel::commands::AppendContext {
            tenant_id: self.tenant_id,
            actor_id: self.actor_id,
            device_id: self.device_id,
            signing_key: None,
        }
    }
}
