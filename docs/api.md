# kernel-api (HTTP) — Overview

The `kernel-api` service provides a local HTTP interface for the UI.

Base URL (default):

- `http://localhost:3006`

## Endpoints (current)

- `GET /health`

### Cases

- `GET /v1/cases`
- `POST /v1/cases`
- `GET /v1/cases/{case_id}`
- `PATCH /v1/cases/{case_id}`

### Events

- `GET /v1/cases/{case_id}/events`

### Objects

- `GET /v1/cases/{case_id}/objects`
- `POST /v1/cases/{case_id}/objects` (multipart upload)
- `GET /v1/cases/{case_id}/objects/{object_id}`
- `POST /v1/cases/{case_id}/objects/{object_id}/metadata`
- `GET /v1/objects/{object_id}/download`

### Records

- `POST /v1/cases/{case_id}/notes`
- `POST /v1/cases/{case_id}/milestones`
- `POST /v1/cases/{case_id}/communications`

### Versions

- `GET /v1/cases/{case_id}/versions`
- `POST /v1/cases/{case_id}/versions`
- `GET /v1/cases/{case_id}/versions/{version_id}`

### Exports

- `GET /v1/cases/{case_id}/exports`
- `POST /v1/cases/{case_id}/exports`
- `GET /v1/cases/{case_id}/exports/{export_id}`

### Releases

- `POST /v1/cases/{case_id}/releases`

### System

- `GET /v1/system`
