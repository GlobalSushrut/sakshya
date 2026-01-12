"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { Badge } from "@/components/atoms/badge";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/atoms/tooltip";
import {
  Shield,
  ShieldCheck,
  ShieldAlert,
  ShieldX,
  Clock,
  Hash,
  Link2,
  CheckCircle2,
  AlertTriangle,
  XCircle,
  Loader2,
} from "lucide-react";

export type IntegrityStatus = "verified" | "pending" | "warning" | "error" | "loading";

interface IntegrityBadgeProps {
  status: IntegrityStatus;
  hash?: string;
  lastVerified?: string;
  chainLength?: number;
  showDetails?: boolean;
  size?: "sm" | "md" | "lg";
  className?: string;
}

const STATUS_CONFIG: Record<IntegrityStatus, {
  icon: React.ElementType;
  label: string;
  description: string;
  color: string;
  bgColor: string;
  borderColor: string;
}> = {
  verified: {
    icon: ShieldCheck,
    label: "Verified",
    description: "Hash chain integrity confirmed",
    color: "text-green-400",
    bgColor: "bg-green-500/10",
    borderColor: "border-green-500/30",
  },
  pending: {
    icon: Clock,
    label: "Pending",
    description: "Verification in progress",
    color: "text-yellow-400",
    bgColor: "bg-yellow-500/10",
    borderColor: "border-yellow-500/30",
  },
  warning: {
    icon: ShieldAlert,
    label: "Warning",
    description: "Potential integrity issue detected",
    color: "text-orange-400",
    bgColor: "bg-orange-500/10",
    borderColor: "border-orange-500/30",
  },
  error: {
    icon: ShieldX,
    label: "Error",
    description: "Integrity verification failed",
    color: "text-red-400",
    bgColor: "bg-red-500/10",
    borderColor: "border-red-500/30",
  },
  loading: {
    icon: Loader2,
    label: "Checking",
    description: "Verifying integrity...",
    color: "text-text-3",
    bgColor: "bg-surface-2",
    borderColor: "border-border",
  },
};

const SIZE_CONFIG = {
  sm: { icon: "size-3", text: "text-xs", padding: "px-1.5 py-0.5" },
  md: { icon: "size-4", text: "text-sm", padding: "px-2 py-1" },
  lg: { icon: "size-5", text: "text-base", padding: "px-3 py-1.5" },
};

export function IntegrityBadge({
  status,
  hash,
  lastVerified,
  chainLength,
  showDetails = false,
  size = "md",
  className,
}: IntegrityBadgeProps) {
  const config = STATUS_CONFIG[status];
  const sizeConfig = SIZE_CONFIG[size];
  const Icon = config.icon;

  const badge = (
    <div
      className={cn(
        "inline-flex items-center gap-1.5 rounded-sm border font-medium",
        config.bgColor,
        config.borderColor,
        sizeConfig.padding,
        sizeConfig.text,
        className
      )}
    >
      <Icon className={cn(sizeConfig.icon, config.color, status === "loading" && "animate-spin")} />
      <span className={config.color}>{config.label}</span>
    </div>
  );

  if (!showDetails) {
    return (
      <TooltipProvider>
        <Tooltip>
          <TooltipTrigger asChild>{badge}</TooltipTrigger>
          <TooltipContent side="bottom" className="max-w-xs">
            <p className="font-medium">{config.label}</p>
            <p className="text-xs text-text-3">{config.description}</p>
          </TooltipContent>
        </Tooltip>
      </TooltipProvider>
    );
  }

  return (
    <TooltipProvider>
      <Tooltip>
        <TooltipTrigger asChild>{badge}</TooltipTrigger>
        <TooltipContent side="bottom" className="max-w-sm p-3">
          <div className="space-y-2">
            <div className="flex items-center gap-2">
              <Icon className={cn("size-5", config.color)} />
              <div>
                <p className="font-medium">{config.label}</p>
                <p className="text-xs text-text-3">{config.description}</p>
              </div>
            </div>
            
            {hash && (
              <div className="flex items-center gap-2 text-xs">
                <Hash className="size-3.5 text-text-3" />
                <code className="font-mono text-text-2 bg-surface-2 px-1.5 py-0.5 rounded">
                  {hash.slice(0, 16)}...{hash.slice(-8)}
                </code>
              </div>
            )}
            
            {chainLength !== undefined && (
              <div className="flex items-center gap-2 text-xs">
                <Link2 className="size-3.5 text-text-3" />
                <span className="text-text-2">{chainLength} events in chain</span>
              </div>
            )}
            
            {lastVerified && (
              <div className="flex items-center gap-2 text-xs">
                <Clock className="size-3.5 text-text-3" />
                <span className="text-text-2">
                  Verified: {new Date(lastVerified).toLocaleString()}
                </span>
              </div>
            )}
          </div>
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  );
}

// Compact version for lists
interface IntegrityIndicatorProps {
  status: IntegrityStatus;
  className?: string;
}

export function IntegrityIndicator({ status, className }: IntegrityIndicatorProps) {
  const config = STATUS_CONFIG[status];
  const Icon = config.icon;

  return (
    <TooltipProvider>
      <Tooltip>
        <TooltipTrigger asChild>
          <div className={cn("inline-flex", className)}>
            <Icon className={cn("size-4", config.color, status === "loading" && "animate-spin")} />
          </div>
        </TooltipTrigger>
        <TooltipContent side="top">
          <p className="text-xs">{config.description}</p>
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  );
}

// Full verification card for detailed view
interface IntegrityCardProps {
  status: IntegrityStatus;
  evidenceId: string;
  contentHash: string;
  eventHash: string;
  chainHeadHash: string;
  eventCount: number;
  lastVerified: string;
  onVerifyNow?: () => void;
  className?: string;
}

export function IntegrityCard({
  status,
  evidenceId,
  contentHash,
  eventHash,
  chainHeadHash,
  eventCount,
  lastVerified,
  onVerifyNow,
  className,
}: IntegrityCardProps) {
  const config = STATUS_CONFIG[status];
  const Icon = config.icon;

  return (
    <div className={cn("border rounded-sm p-4", config.borderColor, config.bgColor, className)}>
      <div className="flex items-start justify-between mb-4">
        <div className="flex items-center gap-3">
          <div className={cn("size-10 rounded-full flex items-center justify-center", config.bgColor, "border", config.borderColor)}>
            <Icon className={cn("size-5", config.color, status === "loading" && "animate-spin")} />
          </div>
          <div>
            <h4 className="font-semibold text-text">{config.label}</h4>
            <p className="text-xs text-text-2">{config.description}</p>
          </div>
        </div>
        {onVerifyNow && status !== "loading" && (
          <button
            onClick={onVerifyNow}
            className="text-xs text-action hover:underline"
          >
            Verify Now
          </button>
        )}
      </div>

      <div className="space-y-3">
        <HashRow label="Content Hash" value={contentHash} icon={Hash} status={status === "verified" ? "valid" : status === "error" ? "invalid" : "neutral"} />
        <HashRow label="Event Hash" value={eventHash} icon={Link2} status={status === "verified" ? "valid" : status === "error" ? "invalid" : "neutral"} />
        <HashRow label="Chain Head" value={chainHeadHash} icon={Shield} status={status === "verified" ? "valid" : status === "error" ? "invalid" : "neutral"} />
      </div>

      <div className="flex items-center justify-between mt-4 pt-3 border-t border-border text-xs text-text-3">
        <span>{eventCount} events in chain</span>
        <span>Last verified: {new Date(lastVerified).toLocaleString()}</span>
      </div>
    </div>
  );
}

function HashRow({ 
  label, 
  value, 
  icon: Icon, 
  status 
}: { 
  label: string; 
  value: string; 
  icon: React.ElementType;
  status: "valid" | "invalid" | "neutral";
}) {
  const statusColors = {
    valid: "text-green-400",
    invalid: "text-red-400",
    neutral: "text-text-3",
  };

  const StatusIcon = status === "valid" ? CheckCircle2 : status === "invalid" ? XCircle : Clock;

  return (
    <div className="flex items-center justify-between">
      <div className="flex items-center gap-2 text-xs text-text-2">
        <Icon className="size-3.5 text-text-3" />
        <span>{label}</span>
      </div>
      <div className="flex items-center gap-2">
        <code className="font-mono text-xs text-text-3 bg-surface-2 px-2 py-0.5 rounded">
          {value.slice(0, 12)}...{value.slice(-6)}
        </code>
        <StatusIcon className={cn("size-3.5", statusColors[status])} />
      </div>
    </div>
  );
}
