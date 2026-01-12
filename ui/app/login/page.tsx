"use client";

import * as React from "react";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Label } from "@/components/atoms/label";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/components/atoms/card";
import { ShieldCheck, Fingerprint, Lock, ArrowRight } from "lucide-react";
import { useRouter } from "next/navigation";
import {
  defaultSessionDurationMs,
  getOperatorProfile,
  getSecurityMode,
  isDemoMode,
  isSessionUnlocked,
  setOperatorProfile,
  setSecurityMode,
  unlockSession,
  type SecurityMode,
} from "@/lib/security";

export default function LoginPage() {
  const router = useRouter();
  const [isLoading, setIsLoading] = React.useState(false);
  const [mode, setMode] = React.useState<SecurityMode>("individual");
  const [identifier, setIdentifier] = React.useState("");
  const [displayName, setDisplayName] = React.useState("");
  const [orgId, setOrgId] = React.useState("");
  const [passphrase, setPassphrase] = React.useState("");

  const demoMode = isDemoMode();

  React.useEffect(() => {
    const m = getSecurityMode();
    const op = getOperatorProfile();
    setMode(m);
    setIdentifier(op.identifier || "");
    setDisplayName(op.display_name || "");
    setOrgId(op.organization_id || "");

    if (isSessionUnlocked() && op.identifier) {
      router.push("/");
    }
  }, [router]);

  const handleLogin = (e: React.FormEvent) => {
    e.preventDefault();
    setIsLoading(true);

    setSecurityMode(mode);
    setOperatorProfile({
      identifier: identifier.trim(),
      display_name: displayName.trim() || identifier.trim(),
      organization_id: orgId.trim() || undefined,
    });

    unlockSession(defaultSessionDurationMs(mode));

    // Mock login delay
    setTimeout(() => {
      setIsLoading(false);
      router.push("/");
    }, 1500);
  };

  const handleGuestLogin = () => {
    setSecurityMode("individual");
    setOperatorProfile({
      identifier: "guest",
      display_name: "Guest",
    });
    unlockSession(defaultSessionDurationMs("individual"));
    router.push("/");
  };

  return (
    <div className="min-h-screen flex items-center justify-center bg-bg relative overflow-hidden">
      {/* Background Ambience */}
      <div className="absolute inset-0 bg-grid-white/[0.02] bg-[size:60px_60px]" />
      <div className="absolute h-full w-full bg-bg [mask-image:radial-gradient(ellipse_at_center,transparent_20%,black)] pointer-events-none" />

      <Card className="w-full max-w-md border-border bg-surface-1/50 backdrop-blur-xl relative z-10 shadow-2xl">
        <CardHeader className="space-y-1 text-center">
          <div className="flex justify-center mb-4">
            <div className="size-12 rounded-full bg-action/10 flex items-center justify-center border border-action/20">
              <ShieldCheck className="size-6 text-action" />
            </div>
          </div>
          <CardTitle className="text-2xl font-bold tracking-tight">
            SĀKSHYA
          </CardTitle>
          <CardDescription className="text-text-2">
            Secure Chain of Custody System
          </CardDescription>
        </CardHeader>
        <CardContent>
          <form onSubmit={handleLogin} className="space-y-4">
            <div className="space-y-2">
              <Label>Security Mode</Label>
              <div className="grid grid-cols-2 gap-2">
                <Button
                  type="button"
                  variant={mode === "individual" ? "default" : "outline"}
                  onClick={() => setMode("individual")}
                >
                  Individual
                </Button>
                <Button
                  type="button"
                  variant={mode === "organization" ? "default" : "outline"}
                  onClick={() => setMode("organization")}
                >
                  Organization
                </Button>
              </div>
              <div className="text-xs text-text-2">
                {mode === "individual"
                  ? "Strict integrity, simple UX. Unlock once per session."
                  : "Full audit workflow (recommended for teams)."
                }
              </div>
            </div>

            <div className="space-y-2">
              <Label htmlFor="identity">Operator Identity</Label>
              <div className="relative">
                <Fingerprint className="absolute left-3 top-2.5 h-4 w-4 text-text-3" />
                <Input 
                  id="identity" 
                  placeholder={mode === "individual" ? "Your email / phone / label" : "Officer ID or Email"}
                  className="pl-9 bg-surface-2"
                  value={identifier}
                  onChange={(e) => setIdentifier(e.target.value)}
                  required
                />
              </div>
            </div>

            <div className="space-y-2">
              <Label htmlFor="display-name">Display Name</Label>
              <Input
                id="display-name"
                placeholder={mode === "individual" ? "Your name" : "Officer / operator name"}
                className="bg-surface-2"
                value={displayName}
                onChange={(e) => setDisplayName(e.target.value)}
              />
            </div>

            {mode === "organization" && (
              <div className="space-y-2">
                <Label htmlFor="org-id">Organization ID</Label>
                <Input
                  id="org-id"
                  placeholder="org_example_department"
                  className="bg-surface-2 font-mono text-xs"
                  value={orgId}
                  onChange={(e) => setOrgId(e.target.value)}
                />
              </div>
            )}

            <div className="space-y-2">
              <Label htmlFor="key">Private Key Passphrase</Label>
              <div className="relative">
                <Lock className="absolute left-3 top-2.5 h-4 w-4 text-text-3" />
                <Input 
                  id="key" 
                  type="password" 
                  className="pl-9 bg-surface-2"
                  value={passphrase}
                  onChange={(e) => setPassphrase(e.target.value)}
                  required
                />
              </div>
              <div className="text-xs text-text-2">
                Unlocks signing for this session.
                {mode === "individual" ? " Default session: 8 hours." : " Default session: 2 hours."}
              </div>
            </div>
            <Button type="submit" className="w-full" disabled={isLoading}>
              {isLoading ? (
                "Authenticating..."
              ) : (
                <>
                  Authenticate
                  <ArrowRight className="ml-2 size-4" />
                </>
              )}
            </Button>

            {demoMode && (
              <Button
                type="button"
                variant="outline"
                className="w-full"
                disabled={isLoading}
                onClick={handleGuestLogin}
              >
                Continue as Guest
              </Button>
            )}
          </form>
        </CardContent>
        <CardFooter className="flex flex-col space-y-4 border-t border-border/50 pt-6">
          <div className="text-xs text-center text-text-3 space-y-1">
            <p>Access to this system is restricted to authorized personnel.</p>
            <p>All actions are cryptographically signed and logged.</p>
          </div>
          <div className="flex justify-center gap-4 text-xs text-text-2">
             <span className="flex items-center gap-1">
               <span className="size-1.5 rounded-full bg-ok" />
               System Online
             </span>
             <span className="flex items-center gap-1">
               <span className="size-1.5 rounded-full bg-action" />
               v0.9.4-alpha
             </span>
          </div>
        </CardFooter>
      </Card>
    </div>
  );
}
