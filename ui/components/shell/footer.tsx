import * as React from "react";
import { cn } from "@/lib/utils";
import { Badge } from "@/components/atoms/badge";
import { ShieldCheck, Wifi, HardDrive } from "lucide-react";

interface FooterProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function Footer({ className, ...props }: FooterProps) {
  // Mock system state
  const systemState = {
    deviceId: "dev_01_workstation_a",
    integrity: "secure", // secure | broken
    sync: "offline", // offline | syncing | synced
    version: "v0.9.4-alpha",
    dbHash: "8f7a...9c21",
  };

  return (
    <div
      className={cn(
        "flex h-8 items-center justify-between border-t border-border bg-surface-1 px-4 text-xs font-medium text-text-2 select-none",
        className
      )}
      {...props}
    >
      {/* Left: Device Identity */}
      <div className="flex items-center gap-4">
        <div className="flex items-center gap-1.5 font-mono text-text-3">
          <HardDrive className="size-3.5" />
          <span>{systemState.deviceId}</span>
        </div>
        <div className="h-3 w-[1px] bg-border" />
        <div className="flex items-center gap-1.5 font-mono text-text-3">
          <span>hash:{systemState.dbHash}</span>
        </div>
      </div>

      {/* Right: Integrity & Sync */}
      <div className="flex items-center gap-4">
        <div className="flex items-center gap-1.5">
          <span>Kernel {systemState.version}</span>
        </div>
        <div className="h-3 w-[1px] bg-border" />
        
        {/* Sync Status */}
        <div className={cn(
          "flex items-center gap-1.5",
          systemState.sync === "offline" ? "text-text-3" : "text-action"
        )}>
          <Wifi className="size-3.5" />
          <span className="uppercase tracking-wider text-[10px]">
            {systemState.sync}
          </span>
        </div>

        {/* Integrity Badge */}
        <div className={cn(
          "flex items-center gap-1.5",
          systemState.integrity === "secure" ? "text-ok" : "text-error"
        )}>
          <ShieldCheck className="size-3.5" />
          <span className="uppercase tracking-wider text-[10px]">
            {systemState.integrity === "secure" ? "Integrity OK" : "CHAIN BROKEN"}
          </span>
        </div>
      </div>
    </div>
  );
}
