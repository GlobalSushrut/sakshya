"use client";

import * as React from "react";
import { MainLayout } from "@/components/shell/main-layout";
import { Button } from "@/components/atoms/button";
import { Separator } from "@/components/atoms/separator";
import { Input } from "@/components/atoms/input";
import { Label } from "@/components/atoms/label";
import { Badge } from "@/components/atoms/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/atoms/card";
import { 
  User, 
  Key, 
  HardDrive, 
  FileOutput, 
  ShieldAlert, 
  RotateCw, 
  Fingerprint,
  Smartphone
} from "lucide-react";
import { cn } from "@/lib/utils";
import {
  defaultSessionDurationMs,
  getOperatorProfile,
  getSecurityMode,
  isSessionUnlocked,
  lockSession,
  setOperatorProfile,
  setSecurityMode,
  unlockSession,
  type SecurityMode,
} from "@/lib/security";

import { 
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/atoms/alert-dialog";

export default function SettingsPage() {
  const [activeTab, setActiveTab] = React.useState<"identity" | "keys" | "device" | "exports">("identity");
  const [isRotating, setIsRotating] = React.useState(false);

  const [mode, setMode] = React.useState<SecurityMode>("individual");
  const [identifier, setIdentifier] = React.useState("");
  const [displayName, setDisplayName] = React.useState("");
  const [organizationId, setOrganizationId] = React.useState("");
  const [, setTick] = React.useState(0);

  React.useEffect(() => {
    const m = getSecurityMode();
    const op = getOperatorProfile();
    setMode(m);
    setIdentifier(op.identifier || "");
    setDisplayName(op.display_name || "");
    setOrganizationId(op.organization_id || "");
  }, []);

  const isUnlocked = isSessionUnlocked();

  const handleRotateKey = () => {
    setIsRotating(true);
    // Mock async action
    setTimeout(() => setIsRotating(false), 2000);
  };

  const sidebarItems = [
    { id: "identity", label: "Identity", icon: User },
    { id: "keys", label: "Cryptographic Keys", icon: Key },
    { id: "device", label: "Device Configuration", icon: HardDrive },
    { id: "exports", label: "Export Profiles", icon: FileOutput },
  ];

  return (
    <MainLayout>
      <div className="flex h-full bg-bg">
        {/* Settings Sidebar */}
        <div className="w-64 border-r border-border bg-surface-1 p-6 flex flex-col gap-6">
          <div>
            <h1 className="text-xl font-bold text-text mb-1">Settings</h1>
            <p className="text-xs text-text-2">System configuration</p>
          </div>
          
          <nav className="space-y-1">
            {sidebarItems.map((item) => (
              <Button
                key={item.id}
                variant="ghost"
                className={cn(
                  "w-full justify-start", 
                  activeTab === item.id ? "bg-surface-2 text-text font-medium" : "text-text-2"
                )}
                onClick={() => setActiveTab(item.id as any)}
              >
                <item.icon className="mr-2 size-4" />
                {item.label}
              </Button>
            ))}
          </nav>
        </div>

        {/* Settings Content */}
        <div className="flex-1 overflow-y-auto bg-bg p-8">
          <div className="max-w-2xl space-y-8">
            
            {activeTab === "identity" && (
              <div className="space-y-6">
                <div>
                  <h2 className="text-lg font-medium text-text">Identity Management</h2>
                  <p className="text-sm text-text-2">Manage your operator identity and signing credentials.</p>
                </div>
                <Separator />

                <Card>
                  <CardHeader>
                    <CardTitle>Security Mode</CardTitle>
                    <CardDescription>
                      Individual mode is strict but manageable. Organization mode is for teams and compliance.
                    </CardDescription>
                  </CardHeader>
                  <CardContent className="space-y-3">
                    <div className="grid grid-cols-2 gap-2">
                      <Button
                        type="button"
                        variant={mode === "individual" ? "default" : "outline"}
                        onClick={() => {
                          setMode("individual");
                          setSecurityMode("individual");
                        }}
                      >
                        Individual
                      </Button>
                      <Button
                        type="button"
                        variant={mode === "organization" ? "default" : "outline"}
                        onClick={() => {
                          setMode("organization");
                          setSecurityMode("organization");
                        }}
                      >
                        Organization
                      </Button>
                    </div>

                    <div className="flex items-center justify-between p-3 border border-border rounded-sm bg-surface-2">
                      <div className="space-y-0.5">
                        <div className="text-sm font-medium text-text">Signing Session</div>
                        <div className="text-xs text-text-2">
                          {isUnlocked
                            ? "Unlocked (you can add evidence and sign records)"
                            : "Locked (unlock required to sign actions)"}
                        </div>
                      </div>
                      <div className="flex gap-2">
                        <Button
                          size="sm"
                          variant={isUnlocked ? "outline" : "default"}
                          onClick={() => {
                            if (isUnlocked) {
                              lockSession();
                              setTick((x) => x + 1);
                              return;
                            }
                            const pass = window.prompt("Enter passphrase to unlock signing for this session");
                            if (!pass) return;
                            unlockSession(defaultSessionDurationMs(mode));
                            setTick((x) => x + 1);
                          }}
                        >
                          {isUnlocked ? "Lock" : "Unlock"}
                        </Button>
                      </div>
                    </div>
                  </CardContent>
                </Card>
                
                <Card>
                  <CardHeader>
                    <CardTitle>Operator Profile</CardTitle>
                    <CardDescription>This identity is embedded in every audit record.</CardDescription>
                  </CardHeader>
                  <CardContent className="space-y-4">
                    <div className="grid gap-2">
                      <Label>Display Name</Label>
                      <Input
                        value={displayName}
                        onChange={(e) => setDisplayName(e.target.value)}
                        onBlur={() =>
                          setOperatorProfile({
                            identifier: identifier.trim(),
                            display_name: displayName.trim() || identifier.trim(),
                            organization_id: organizationId.trim() || undefined,
                          })
                        }
                      />
                    </div>
                    <div className="grid gap-2">
                      <Label>Identifier</Label>
                      <Input
                        value={identifier}
                        onChange={(e) => setIdentifier(e.target.value)}
                        onBlur={() =>
                          setOperatorProfile({
                            identifier: identifier.trim(),
                            display_name: displayName.trim() || identifier.trim(),
                            organization_id: organizationId.trim() || undefined,
                          })
                        }
                        className={cn(mode === "organization" && "font-mono text-xs")}
                      />
                    </div>
                    {mode === "organization" && (
                      <div className="grid gap-2">
                        <Label>Organization ID</Label>
                        <Input
                          value={organizationId}
                          onChange={(e) => setOrganizationId(e.target.value)}
                          onBlur={() =>
                            setOperatorProfile({
                              identifier: identifier.trim(),
                              display_name: displayName.trim() || identifier.trim(),
                              organization_id: organizationId.trim() || undefined,
                            })
                          }
                          className="font-mono text-xs"
                        />
                      </div>
                    )}
                  </CardContent>
                </Card>
              </div>
            )}

            {activeTab === "keys" && (
              <div className="space-y-6">
                <div>
                  <h2 className="text-lg font-medium text-text">Cryptographic Keys</h2>
                  <p className="text-sm text-text-2">Manage the keys used to sign evidence and events.</p>
                </div>
                <Separator />

                <Card className="border-l-4 border-l-ok">
                  <CardHeader>
                    <div className="flex items-center justify-between">
                      <div className="space-y-1">
                        <CardTitle>Active Signing Key</CardTitle>
                        <CardDescription>Used for all current operations.</CardDescription>
                      </div>
                      <Badge variant="verified" className="h-6">Active</Badge>
                    </div>
                  </CardHeader>
                  <CardContent className="space-y-4">
                    <div className="p-3 bg-surface-2 rounded-sm border border-border flex items-center gap-3">
                      <Fingerprint className="size-5 text-action" />
                      <div className="flex-1 min-w-0">
                        <div className="text-xs text-text-2 uppercase tracking-wider">Key Fingerprint</div>
                        <div className="text-sm font-mono truncate">sha256:8f7a...9c21</div>
                      </div>
                    </div>
                    <div className="flex gap-4 text-xs text-text-2">
                      <span>Created: <strong>Jan 01, 2026</strong></span>
                      <span>Expires: <strong>Jan 01, 2027</strong></span>
                    </div>
                  </CardContent>
                </Card>

                <Card>
                  <CardHeader>
                    <CardTitle>Key Rotation</CardTitle>
                    <CardDescription>Rotate keys if you suspect compromise or as per policy.</CardDescription>
                  </CardHeader>
                  <CardContent>
                    <div className="flex items-center gap-4 p-4 border border-border/50 bg-error/5 rounded-sm">
                      <ShieldAlert className="size-6 text-error" />
                      <div className="flex-1">
                        <h4 className="text-sm font-medium text-text">Rotation Policy</h4>
                        <p className="text-xs text-text-2">Rotating keys requires 2FA confirmation and will create an audit event.</p>
                      </div>
                      <Button variant="destructive" size="sm">
                        <RotateCw className="mr-2 size-3.5" />
                        Rotate Key
                      </Button>
                    </div>
                  </CardContent>
                </Card>
              </div>
            )}

            {activeTab === "device" && (
              <div className="space-y-6">
                <div>
                  <h2 className="text-lg font-medium text-text">Device Configuration</h2>
                  <p className="text-sm text-text-2">Hardware binding and local storage settings.</p>
                </div>
                <Separator />

                <Card>
                  <CardHeader>
                    <CardTitle>This Device</CardTitle>
                  </CardHeader>
                  <CardContent className="space-y-4">
                    <div className="grid gap-2">
                      <Label>Device ID</Label>
                      <div className="flex items-center gap-2">
                        <Input defaultValue="dev_01_workstation_a" readOnly className="font-mono" />
                        <Badge variant="outline">Trusted</Badge>
                      </div>
                    </div>
                    <div className="grid gap-2">
                      <Label>Local Storage Path</Label>
                      <Input defaultValue="/var/lib/sakshya/data" readOnly className="font-mono text-xs" />
                    </div>
                  </CardContent>
                </Card>
              </div>
            )}

            {activeTab === "exports" && (
              <div className="space-y-6">
                <div>
                  <h2 className="text-lg font-medium text-text">Export Profiles</h2>
                  <p className="text-sm text-text-2">Configure defaults for case exports.</p>
                </div>
                <Separator />

                <div className="grid gap-4">
                  <Card className="cursor-pointer hover:border-action transition-colors">
                    <CardHeader className="pb-3">
                      <CardTitle className="text-base">Full Audit Pack</CardTitle>
                      <CardDescription>Includes raw evidence, all metadata, and full verification chain.</CardDescription>
                    </CardHeader>
                    <CardContent>
                      <Badge variant="outline">Default</Badge>
                    </CardContent>
                  </Card>
                  
                  <Card className="cursor-pointer hover:border-action transition-colors">
                    <CardHeader className="pb-3">
                      <CardTitle className="text-base">Disclosure / Discovery</CardTitle>
                      <CardDescription>Standard PDF reports and native files. Excludes internal AI traces.</CardDescription>
                    </CardHeader>
                  </Card>
                </div>
              </div>
            )}

          </div>
        </div>
      </div>
    </MainLayout>
  );
}
