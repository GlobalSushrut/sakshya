//! Case queries.

use crate::error::{KernelError, KernelResult};
use rusqlite::Connection;
use sakshya_types::{ActorId, CaseId, DeviceId, TenantId, Timestamp};

/// Case information from the registry.
#[derive(Debug, Clone)]
pub struct CaseInfo {
    pub case_id: CaseId,
    pub tenant_id: TenantId,
    pub title: String,
    pub category: String,
    pub status: String,
    pub created_at: Timestamp,
    pub created_by: ActorId,
    pub created_device_id: DeviceId,
}

/// Get a single case by ID.
pub fn get_case(conn: &Connection, case_id: &CaseId) -> KernelResult<CaseInfo> {
    let row = conn.query_row(
        "SELECT case_id, tenant_id, title, category, status, created_at, created_by, created_device_id
         FROM cases WHERE case_id = ?",
        [case_id.to_string()],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
            ))
        },
    );

    match row {
        Ok((case_id_str, tenant_id_str, title, category, status, created_at_str, created_by_str, device_id_str)) => {
            Ok(CaseInfo {
                case_id: CaseId::parse(&case_id_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
                tenant_id: TenantId::parse(&tenant_id_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
                title,
                category,
                status,
                created_at: Timestamp::parse_rfc3339(&created_at_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
                created_by: ActorId::parse(&created_by_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
                created_device_id: DeviceId::parse(&device_id_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
            })
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Err(KernelError::CaseNotFound(*case_id)),
        Err(e) => Err(e.into()),
    }
}

/// List cases for a tenant.
pub fn list_cases(conn: &Connection, tenant_id: &TenantId) -> KernelResult<Vec<CaseInfo>> {
    let mut stmt = conn.prepare(
        "SELECT case_id, tenant_id, title, category, status, created_at, created_by, created_device_id
         FROM cases WHERE tenant_id = ? ORDER BY created_at DESC",
    )?;

    let rows = stmt.query_map([tenant_id.to_string()], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, String>(7)?,
        ))
    })?;

    let mut cases = Vec::new();
    for row in rows {
        let (case_id_str, tenant_id_str, title, category, status, created_at_str, created_by_str, device_id_str) = row?;
        cases.push(CaseInfo {
            case_id: CaseId::parse(&case_id_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
            tenant_id: TenantId::parse(&tenant_id_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
            title,
            category,
            status,
            created_at: Timestamp::parse_rfc3339(&created_at_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
            created_by: ActorId::parse(&created_by_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
            created_device_id: DeviceId::parse(&device_id_str).map_err(|e| KernelError::InvalidState(e.to_string()))?,
        });
    }

    Ok(cases)
}
