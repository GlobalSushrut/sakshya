export type SecurityMode = "individual" | "organization";

const KEY_MODE = "sakshya.security_mode";
const KEY_OPERATOR = "sakshya.operator";
const KEY_UNLOCK_UNTIL = "sakshya.session_unlock_until";

function isTruthyEnv(v: string | undefined): boolean {
  if (!v) return false;
  const s = v.trim().toLowerCase();
  return s === "1" || s === "true" || s === "yes" || s === "on";
}

export function isAuthDisabled(): boolean {
  return isTruthyEnv(process.env.NEXT_PUBLIC_DISABLE_AUTH);
}

export function isDemoMode(): boolean {
  return isTruthyEnv(process.env.NEXT_PUBLIC_DEMO_MODE);
}

export interface OperatorProfile {
  identifier: string;
  display_name: string;
  organization_id?: string;
}

export function getSecurityMode(): SecurityMode {
  try {
    const raw = localStorage.getItem(KEY_MODE);
    if (raw === "organization" || raw === "individual") return raw;
  } catch {
    // ignore
  }
  return "individual";
}

export function setSecurityMode(mode: SecurityMode) {
  try {
    localStorage.setItem(KEY_MODE, mode);
  } catch {
    // ignore
  }
}

export function getOperatorProfile(): OperatorProfile {
  const bypass = isAuthDisabled();

  try {
    const raw = localStorage.getItem(KEY_OPERATOR);
    if (raw) {
      const parsed = JSON.parse(raw) as OperatorProfile;
      if (parsed?.identifier && parsed?.display_name) return parsed;
    }
  } catch {
    // ignore
  }

  if (bypass) {
    return {
      identifier: "guest",
      display_name: "Guest",
    };
  }

  return {
    identifier: "",
    display_name: "",
  };
}

export function setOperatorProfile(profile: OperatorProfile) {
  try {
    localStorage.setItem(KEY_OPERATOR, JSON.stringify(profile));
  } catch {
    // ignore
  }
}

export function unlockSession(durationMs: number) {
  const until = Date.now() + durationMs;
  try {
    sessionStorage.setItem(KEY_UNLOCK_UNTIL, String(until));
  } catch {
    // ignore
  }
}

export function lockSession() {
  try {
    sessionStorage.removeItem(KEY_UNLOCK_UNTIL);
  } catch {
    // ignore
  }
}

export function getSessionUnlockUntil(): number | null {
  try {
    const raw = sessionStorage.getItem(KEY_UNLOCK_UNTIL);
    if (!raw) return null;
    const n = Number(raw);
    if (!Number.isFinite(n)) return null;
    return n;
  } catch {
    return null;
  }
}

export function isSessionUnlocked(): boolean {
  if (isAuthDisabled()) {
    const until = getSessionUnlockUntil();
    if (!until) {
      unlockSession(30 * 24 * 60 * 60 * 1000);
    }
    return true;
  }
  const until = getSessionUnlockUntil();
  if (!until) return false;
  return until > Date.now();
}

export function defaultSessionDurationMs(mode: SecurityMode): number {
  if (mode === "organization") return 2 * 60 * 60 * 1000;
  return 8 * 60 * 60 * 1000;
}
