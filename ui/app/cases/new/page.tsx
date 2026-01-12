"use client";

import * as React from "react";
import { MainLayout } from "@/components/shell/main-layout";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Label } from "@/components/atoms/label";
import { Textarea } from "@/components/atoms/textarea";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/atoms/select";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/atoms/card";
import { ArrowLeft, Plus, ShieldCheck, AlertCircle } from "lucide-react";
import { useRouter } from "next/navigation";
import { useCreateCase } from "@/lib/hooks/use-cases";
import { useSystemStatus } from "@/lib/hooks/use-system";

// Case categories matching USE_CASES.md
const CASE_CATEGORIES = [
  { value: "criminal", label: "Criminal Investigation" },
  { value: "fraud", label: "Fraud Investigation" },
  { value: "incident", label: "Incident Response" },
  { value: "security_incident", label: "Security Incident" },
  { value: "litigation", label: "Civil Litigation" },
  { value: "audit", label: "Internal Audit" },
  { value: "tax_preparation", label: "Tax Preparation" },
  { value: "patient_safety", label: "Patient Safety" },
  { value: "clinical_trial", label: "Clinical Trial" },
  { value: "hr", label: "HR Investigation" },
  { value: "dispute", label: "Dispute Resolution" },
  { value: "compliance", label: "Compliance Review" },
  { value: "other", label: "Other" },
];

export default function NewCasePage() {
  const router = useRouter();
  const { createCase, isCreating, error: createError } = useCreateCase();
  const { status: systemStatus } = useSystemStatus();
  
  const [title, setTitle] = React.useState("");
  const [category, setCategory] = React.useState("criminal");
  const [description, setDescription] = React.useState("");
  const [submitError, setSubmitError] = React.useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSubmitError(null);
    
    if (!title.trim()) {
      setSubmitError("Case title is required");
      return;
    }
    
    try {
      const result = await createCase({ title: title.trim(), category });
      if (result?.case_id) {
        router.push(`/cases/${result.case_id}`);
      }
    } catch (err) {
      setSubmitError(err instanceof Error ? err.message : "Failed to create case");
    }
  };

  return (
    <MainLayout>
      <div className="flex h-full flex-col bg-bg">
        {/* Header */}
        <div className="flex items-center gap-4 border-b border-border bg-surface-1 p-4">
          <Button variant="ghost" size="icon" onClick={() => router.back()}>
            <ArrowLeft className="size-4" />
          </Button>
          <div>
            <h1 className="text-lg font-semibold text-text">New Case</h1>
            <p className="text-xs text-text-2">Initialize a secure chain of custody</p>
          </div>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-8">
          <div className="mx-auto max-w-2xl">
            <form onSubmit={handleSubmit} className="space-y-8">
              
              <Card>
                <CardHeader>
                  <CardTitle>Case Details</CardTitle>
                  <CardDescription>
                    Basic information about the investigation. This will be the genesis block of the case chain.
                  </CardDescription>
                </CardHeader>
                <CardContent className="space-y-6">
                  <div className="space-y-2">
                    <Label htmlFor="title">Case Title *</Label>
                    <Input 
                      id="title" 
                      placeholder="e.g. Case 2024-0542: Burglary Investigation" 
                      value={title}
                      onChange={(e) => setTitle(e.target.value)}
                      required 
                    />
                    <p className="text-xs text-text-3">A descriptive title for the case file</p>
                  </div>

                  <div className="space-y-2">
                    <Label>Case Category *</Label>
                    <Select value={category} onValueChange={setCategory}>
                      <SelectTrigger>
                        <SelectValue placeholder="Select category" />
                      </SelectTrigger>
                      <SelectContent>
                        {CASE_CATEGORIES.map((cat) => (
                          <SelectItem key={cat.value} value={cat.value}>
                            {cat.label}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                    <p className="text-xs text-text-3">Determines workflow and evidence requirements</p>
                  </div>

                  <div className="space-y-2">
                    <Label htmlFor="description">Initial Report (Optional)</Label>
                    <Textarea 
                      id="description" 
                      placeholder="Brief summary of the incident, allegation, or scope of investigation..." 
                      className="min-h-[120px]"
                      value={description}
                      onChange={(e) => setDescription(e.target.value)}
                    />
                    <p className="text-xs text-text-3">This will be recorded as the first note in the case</p>
                  </div>
                  
                  {(submitError || createError) && (
                    <div className="flex items-center gap-2 rounded-sm border border-red-500/30 bg-red-500/10 p-3 text-sm text-red-400">
                      <AlertCircle className="size-4 shrink-0" />
                      <span>{submitError || createError?.message}</span>
                    </div>
                  )}
                </CardContent>
              </Card>

              <Card className="border-l-4 border-l-action">
                <CardHeader>
                  <div className="flex items-center gap-2">
                    <ShieldCheck className="size-5 text-action" />
                    <CardTitle>Chain Initialization</CardTitle>
                  </div>
                  <CardDescription>
                    The system will generate a genesis block signed by your current identity key.
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  <div className="flex items-center gap-4 rounded-sm border border-border bg-surface-2 p-3 text-sm">
                    <div className="flex-1">
                      <div className="text-xs font-semibold uppercase text-text-2">Device ID</div>
                      <div className="font-mono text-xs text-text">
                        {systemStatus?.device_id ? `${systemStatus.device_id.slice(0, 12)}...` : "Loading..."}
                      </div>
                    </div>
                    <div className="h-8 w-[1px] bg-border" />
                    <div className="flex-1">
                      <div className="text-xs font-semibold uppercase text-text-2">Integrity</div>
                      <div className={`font-medium ${
                        systemStatus?.integrity === "OK" ? "text-green-400" : 
                        systemStatus?.integrity === "Warning" ? "text-yellow-400" : "text-text-2"
                      }`}>
                        {systemStatus?.integrity || "Checking..."}
                      </div>
                    </div>
                  </div>
                </CardContent>
              </Card>

              <div className="flex justify-end gap-4">
                <Button type="button" variant="ghost" onClick={() => router.back()}>
                  Cancel
                </Button>
                <Button type="submit" disabled={isCreating || !title.trim()}>
                  {isCreating ? (
                    <>Creating Chain...</>
                  ) : (
                    <>
                      <Plus className="mr-2 size-4" />
                      Initialize Case
                    </>
                  )}
                </Button>
              </div>

            </form>
          </div>
        </div>
      </div>
    </MainLayout>
  );
}
