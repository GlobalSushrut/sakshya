"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import { Label } from "@/components/atoms/label";
import { Textarea } from "@/components/atoms/textarea";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/atoms/dialog";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/atoms/select";
import { Badge } from "@/components/atoms/badge";
import {
  Upload,
  FileCheck,
  User,
  MapPin,
  Calendar,
  Shield,
  Hash,
  ChevronRight,
  ChevronLeft,
  Check,
  AlertTriangle,
  Loader2,
  Package,
  Camera,
  Info,
} from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface EvidenceIntakeDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onComplete?: (data: EvidenceIntakeData) => void;
}

export interface EvidenceIntakeData {
  file: File | null;
  canonicalName: string;
  folderPath: string;
  occurredAt: string;
  collectedBy: string;
  collectedAt: string;
  location: string;
  locationType: string;
  preservationMethod: string;
  description: string;
  condition: string;
  witnessName: string;
  tags: string[];
}

const STEPS = [
  { id: "file", title: "Select Evidence", icon: Upload },
  { id: "metadata", title: "Basic Information", icon: FileCheck },
  { id: "collection", title: "Collection Details", icon: Package },
  { id: "preservation", title: "Preservation", icon: Shield },
  { id: "review", title: "Review & Submit", icon: Check },
];

const PRESERVATION_METHODS = [
  { value: "forensic_image", label: "Forensic Image (Bit-for-bit copy)" },
  { value: "write_blocker", label: "Write Blocker Used" },
  { value: "chain_of_custody_bag", label: "Sealed Evidence Bag" },
  { value: "cold_storage", label: "Cold Storage / Air-gapped" },
  { value: "encrypted_container", label: "Encrypted Container" },
  { value: "original_unmodified", label: "Original (Unmodified)" },
  { value: "verified_copy", label: "Verified Copy (Hash matched)" },
  { value: "other", label: "Other" },
];

const LOCATION_TYPES = [
  { value: "crime_scene", label: "Crime Scene" },
  { value: "office", label: "Office / Workplace" },
  { value: "residence", label: "Residence" },
  { value: "vehicle", label: "Vehicle" },
  { value: "digital_device", label: "Digital Device" },
  { value: "cloud_service", label: "Cloud Service" },
  { value: "storage_facility", label: "Storage Facility" },
  { value: "third_party", label: "Third Party Custodian" },
  { value: "other", label: "Other" },
];

const CONDITION_OPTIONS = [
  { value: "excellent", label: "Excellent - Pristine condition" },
  { value: "good", label: "Good - Minor wear" },
  { value: "fair", label: "Fair - Some damage/wear" },
  { value: "poor", label: "Poor - Significant damage" },
  { value: "damaged", label: "Damaged - May affect integrity" },
  { value: "unknown", label: "Unknown" },
];

export function EvidenceIntakeDialog({ open, onOpenChange, onComplete }: EvidenceIntakeDialogProps) {
  const { uploadFile, isUploading } = useCaseWorkspace();
  const [currentStep, setCurrentStep] = React.useState(0);
  const [isSubmitting, setIsSubmitting] = React.useState(false);
  const [dragActive, setDragActive] = React.useState(false);

  const [formData, setFormData] = React.useState<EvidenceIntakeData>({
    file: null,
    canonicalName: "",
    folderPath: "",
    occurredAt: "",
    collectedBy: "",
    collectedAt: new Date().toISOString().split("T")[0],
    location: "",
    locationType: "",
    preservationMethod: "",
    description: "",
    condition: "unknown",
    witnessName: "",
    tags: [],
  });

  const resetForm = () => {
    setFormData({
      file: null,
      canonicalName: "",
      folderPath: "",
      occurredAt: "",
      collectedBy: "",
      collectedAt: new Date().toISOString().split("T")[0],
      location: "",
      locationType: "",
      preservationMethod: "",
      description: "",
      condition: "unknown",
      witnessName: "",
      tags: [],
    });
    setCurrentStep(0);
  };

  const handleClose = () => {
    resetForm();
    onOpenChange(false);
  };

  const handleDrag = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.type === "dragenter" || e.type === "dragover") {
      setDragActive(true);
    } else if (e.type === "dragleave") {
      setDragActive(false);
    }
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragActive(false);
    if (e.dataTransfer.files && e.dataTransfer.files[0]) {
      const file = e.dataTransfer.files[0];
      setFormData({
        ...formData,
        file,
        canonicalName: formData.canonicalName || file.name,
      });
    }
  };

  const handleFileSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files[0]) {
      const file = e.target.files[0];
      setFormData({
        ...formData,
        file,
        canonicalName: formData.canonicalName || file.name,
      });
    }
  };

  const handleSubmit = async () => {
    if (!formData.file || !uploadFile) return;

    setIsSubmitting(true);
    try {
      await uploadFile({
        file: formData.file,
        canonicalName: formData.canonicalName,
        folderPath: formData.folderPath,
        occurredAt: formData.occurredAt,
      });
      onComplete?.(formData);
      handleClose();
    } catch (error) {
      console.error("Failed to upload evidence:", error);
    } finally {
      setIsSubmitting(false);
    }
  };

  const canProceed = () => {
    switch (currentStep) {
      case 0:
        return formData.file !== null;
      case 1:
        return formData.canonicalName.trim() !== "";
      case 2:
        return formData.collectedBy.trim() !== "" && formData.location.trim() !== "";
      case 3:
        return formData.preservationMethod !== "";
      case 4:
        return true;
      default:
        return false;
    }
  };

  const nextStep = () => {
    if (currentStep < STEPS.length - 1 && canProceed()) {
      setCurrentStep(currentStep + 1);
    }
  };

  const prevStep = () => {
    if (currentStep > 0) {
      setCurrentStep(currentStep - 1);
    }
  };

  return (
    <Dialog open={open} onOpenChange={handleClose}>
      <DialogContent className="max-w-2xl max-h-[90vh] overflow-hidden flex flex-col">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Package className="size-5 text-action" />
            Evidence Intake Wizard
          </DialogTitle>
          <DialogDescription>
            Document evidence collection following chain of custody best practices.
          </DialogDescription>
        </DialogHeader>

        {/* Step Progress */}
        <div className="flex items-center justify-between px-2 py-3 border-b border-border">
          {STEPS.map((step, index) => {
            const Icon = step.icon;
            const isActive = index === currentStep;
            const isComplete = index < currentStep;
            return (
              <React.Fragment key={step.id}>
                <button
                  onClick={() => index < currentStep && setCurrentStep(index)}
                  disabled={index > currentStep}
                  className={cn(
                    "flex items-center gap-2 px-2 py-1 rounded-sm transition-colors",
                    isActive && "text-action",
                    isComplete && "text-green-400 cursor-pointer hover:bg-surface-2",
                    !isActive && !isComplete && "text-text-3"
                  )}
                >
                  <div className={cn(
                    "size-7 rounded-full flex items-center justify-center border-2",
                    isActive && "border-action bg-action/10",
                    isComplete && "border-green-500 bg-green-500/10",
                    !isActive && !isComplete && "border-border"
                  )}>
                    {isComplete ? (
                      <Check className="size-4" />
                    ) : (
                      <Icon className="size-4" />
                    )}
                  </div>
                  <span className="text-xs font-medium hidden sm:inline">{step.title}</span>
                </button>
                {index < STEPS.length - 1 && (
                  <ChevronRight className={cn(
                    "size-4 shrink-0",
                    index < currentStep ? "text-green-400" : "text-text-3"
                  )} />
                )}
              </React.Fragment>
            );
          })}
        </div>

        {/* Step Content */}
        <div className="flex-1 overflow-auto py-4 px-1">
          {currentStep === 0 && (
            <div className="space-y-4">
              <div
                onDragEnter={handleDrag}
                onDragLeave={handleDrag}
                onDragOver={handleDrag}
                onDrop={handleDrop}
                className={cn(
                  "border-2 border-dashed rounded-sm p-8 text-center transition-colors",
                  dragActive ? "border-action bg-action/5" : "border-border",
                  formData.file && "border-green-500 bg-green-500/5"
                )}
              >
                {formData.file ? (
                  <div className="space-y-2">
                    <FileCheck className="size-12 mx-auto text-green-400" />
                    <p className="font-medium text-text">{formData.file.name}</p>
                    <p className="text-sm text-text-3">
                      {(formData.file.size / 1024 / 1024).toFixed(2)} MB
                    </p>
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => setFormData({ ...formData, file: null })}
                    >
                      Choose Different File
                    </Button>
                  </div>
                ) : (
                  <div className="space-y-2">
                    <Upload className="size-12 mx-auto text-text-3" />
                    <p className="text-text">Drag and drop evidence file here</p>
                    <p className="text-sm text-text-3">or</p>
                    <label>
                      <input
                        type="file"
                        className="hidden"
                        onChange={handleFileSelect}
                      />
                      <Button variant="outline" asChild>
                        <span>Browse Files</span>
                      </Button>
                    </label>
                  </div>
                )}
              </div>

              <div className="flex items-start gap-2 p-3 border border-border rounded-sm bg-surface-2 text-sm">
                <Info className="size-4 text-action shrink-0 mt-0.5" />
                <div className="text-text-2">
                  <strong>Tip:</strong> Evidence files are hashed using BLAKE3 algorithm upon upload.
                  The hash is recorded in the append-only event log to ensure integrity.
                </div>
              </div>
            </div>
          )}

          {currentStep === 1 && (
            <div className="space-y-4">
              <div className="space-y-2">
                <Label>Evidence Name <span className="text-red-400">*</span></Label>
                <Input
                  placeholder="Descriptive name for this evidence"
                  value={formData.canonicalName}
                  onChange={(e) => setFormData({ ...formData, canonicalName: e.target.value })}
                />
                <p className="text-xs text-text-3">
                  Use a clear, descriptive name that identifies the evidence (e.g., "Suspect_iPhone_12_Forensic_Image")
                </p>
              </div>

              <div className="space-y-2">
                <Label>Folder Path</Label>
                <Input
                  placeholder="Optional folder structure (e.g., /devices/mobile)"
                  value={formData.folderPath}
                  onChange={(e) => setFormData({ ...formData, folderPath: e.target.value })}
                />
              </div>

              <div className="space-y-2">
                <Label>Date/Time of Occurrence</Label>
                <Input
                  type="datetime-local"
                  value={formData.occurredAt}
                  onChange={(e) => setFormData({ ...formData, occurredAt: e.target.value })}
                />
                <p className="text-xs text-text-3">
                  When the evidence was created or when the relevant event occurred
                </p>
              </div>

              <div className="space-y-2">
                <Label>Description</Label>
                <Textarea
                  placeholder="Detailed description of the evidence..."
                  value={formData.description}
                  onChange={(e) => setFormData({ ...formData, description: e.target.value })}
                  rows={3}
                />
              </div>
            </div>
          )}

          {currentStep === 2 && (
            <div className="space-y-4">
              <div className="grid grid-cols-2 gap-4">
                <div className="space-y-2">
                  <Label>Collected By <span className="text-red-400">*</span></Label>
                  <Input
                    placeholder="Name of collector"
                    value={formData.collectedBy}
                    onChange={(e) => setFormData({ ...formData, collectedBy: e.target.value })}
                  />
                </div>
                <div className="space-y-2">
                  <Label>Collection Date</Label>
                  <Input
                    type="date"
                    value={formData.collectedAt}
                    onChange={(e) => setFormData({ ...formData, collectedAt: e.target.value })}
                  />
                </div>
              </div>

              <div className="space-y-2">
                <Label>Collection Location <span className="text-red-400">*</span></Label>
                <Input
                  placeholder="Address or location description"
                  value={formData.location}
                  onChange={(e) => setFormData({ ...formData, location: e.target.value })}
                />
              </div>

              <div className="space-y-2">
                <Label>Location Type</Label>
                <Select
                  value={formData.locationType}
                  onValueChange={(v) => setFormData({ ...formData, locationType: v })}
                >
                  <SelectTrigger>
                    <SelectValue placeholder="Select location type" />
                  </SelectTrigger>
                  <SelectContent>
                    {LOCATION_TYPES.map((type) => (
                      <SelectItem key={type.value} value={type.value}>
                        {type.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>

              <div className="space-y-2">
                <Label>Witness Name</Label>
                <Input
                  placeholder="Optional witness to collection"
                  value={formData.witnessName}
                  onChange={(e) => setFormData({ ...formData, witnessName: e.target.value })}
                />
              </div>
            </div>
          )}

          {currentStep === 3 && (
            <div className="space-y-4">
              <div className="space-y-2">
                <Label>Preservation Method <span className="text-red-400">*</span></Label>
                <Select
                  value={formData.preservationMethod}
                  onValueChange={(v) => setFormData({ ...formData, preservationMethod: v })}
                >
                  <SelectTrigger>
                    <SelectValue placeholder="How was the evidence preserved?" />
                  </SelectTrigger>
                  <SelectContent>
                    {PRESERVATION_METHODS.map((method) => (
                      <SelectItem key={method.value} value={method.value}>
                        {method.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>

              <div className="space-y-2">
                <Label>Evidence Condition</Label>
                <Select
                  value={formData.condition}
                  onValueChange={(v) => setFormData({ ...formData, condition: v })}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {CONDITION_OPTIONS.map((opt) => (
                      <SelectItem key={opt.value} value={opt.value}>
                        {opt.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>

              <div className="flex items-start gap-2 p-3 border border-action/30 rounded-sm bg-action/5 text-sm">
                <Shield className="size-4 text-action shrink-0 mt-0.5" />
                <div className="text-text-2">
                  <strong>Chain of Custody:</strong> Upon submission, a custody intake event will be
                  automatically recorded with your information as the initial handler.
                </div>
              </div>
            </div>
          )}

          {currentStep === 4 && (
            <div className="space-y-4">
              <div className="border border-border rounded-sm divide-y divide-border">
                <div className="p-3 bg-surface-2">
                  <h4 className="font-medium text-text">Review Evidence Details</h4>
                </div>
                
                <div className="p-3 grid grid-cols-2 gap-x-6 gap-y-3 text-sm">
                  <div>
                    <span className="text-text-3">File:</span>
                    <span className="text-text ml-2 font-medium">{formData.file?.name}</span>
                  </div>
                  <div>
                    <span className="text-text-3">Size:</span>
                    <span className="text-text ml-2">{formData.file ? `${(formData.file.size / 1024 / 1024).toFixed(2)} MB` : "—"}</span>
                  </div>
                  <div>
                    <span className="text-text-3">Evidence Name:</span>
                    <span className="text-text ml-2">{formData.canonicalName}</span>
                  </div>
                  <div>
                    <span className="text-text-3">Folder:</span>
                    <span className="text-text ml-2">{formData.folderPath || "/"}</span>
                  </div>
                  <div>
                    <span className="text-text-3">Collected By:</span>
                    <span className="text-text ml-2">{formData.collectedBy}</span>
                  </div>
                  <div>
                    <span className="text-text-3">Collection Date:</span>
                    <span className="text-text ml-2">{formData.collectedAt}</span>
                  </div>
                  <div>
                    <span className="text-text-3">Location:</span>
                    <span className="text-text ml-2">{formData.location}</span>
                  </div>
                  <div>
                    <span className="text-text-3">Preservation:</span>
                    <span className="text-text ml-2">
                      {PRESERVATION_METHODS.find(m => m.value === formData.preservationMethod)?.label}
                    </span>
                  </div>
                  <div>
                    <span className="text-text-3">Condition:</span>
                    <span className="text-text ml-2">
                      {CONDITION_OPTIONS.find(c => c.value === formData.condition)?.label}
                    </span>
                  </div>
                  {formData.witnessName && (
                    <div>
                      <span className="text-text-3">Witness:</span>
                      <span className="text-text ml-2">{formData.witnessName}</span>
                    </div>
                  )}
                </div>

                {formData.description && (
                  <div className="p-3">
                    <span className="text-text-3 text-sm">Description:</span>
                    <p className="text-text text-sm mt-1">{formData.description}</p>
                  </div>
                )}
              </div>

              <div className="flex items-start gap-2 p-3 border border-green-500/30 rounded-sm bg-green-500/5 text-sm">
                <Check className="size-4 text-green-400 shrink-0 mt-0.5" />
                <div className="text-text-2">
                  <strong>Ready to Submit:</strong> The evidence will be hashed, stored securely,
                  and a chain of custody record will be created automatically.
                </div>
              </div>
            </div>
          )}
        </div>

        <DialogFooter className="border-t border-border pt-4">
          <div className="flex items-center justify-between w-full">
            <Button
              variant="ghost"
              onClick={prevStep}
              disabled={currentStep === 0 || isSubmitting}
            >
              <ChevronLeft className="size-4 mr-1" />
              Back
            </Button>
            
            <div className="flex items-center gap-2">
              <Button variant="ghost" onClick={handleClose} disabled={isSubmitting}>
                Cancel
              </Button>
              
              {currentStep < STEPS.length - 1 ? (
                <Button onClick={nextStep} disabled={!canProceed()}>
                  Next
                  <ChevronRight className="size-4 ml-1" />
                </Button>
              ) : (
                <Button onClick={handleSubmit} disabled={isSubmitting || !canProceed()}>
                  {isSubmitting ? (
                    <>
                      <Loader2 className="size-4 mr-2 animate-spin" />
                      Uploading...
                    </>
                  ) : (
                    <>
                      <Upload className="size-4 mr-2" />
                      Submit Evidence
                    </>
                  )}
                </Button>
              )}
            </div>
          </div>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
