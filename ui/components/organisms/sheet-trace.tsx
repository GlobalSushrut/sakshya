"use client";

import * as React from "react";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/components/atoms/sheet";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Badge } from "@/components/atoms/badge";
import { Separator } from "@/components/atoms/separator";
import { FileJson, Activity, Clock, ShieldCheck } from "lucide-react";

interface TraceSheetProps {
  isOpen: boolean;
  onClose: () => void;
  traceId?: string;
  data?: any;
}

export function TraceSheet({ isOpen, onClose, traceId, data }: TraceSheetProps) {
  // Mock data if none provided
  const traceData = data || {
    id: traceId || "trace_8f7a9c21",
    timestamp: "2026-01-10T10:45:00Z",
    actor: "ai_agent_01",
    model: "gpt-4-turbo-preview",
    input_tokens: 1250,
    output_tokens: 150,
    steps: [
      {
        id: "step_1",
        type: "retrieval",
        query: "witness statement vehicle color",
        results: 3
      },
      {
        id: "step_2",
        type: "analysis",
        reasoning: "Comparing witness statement A vs B regarding blue sedan."
      }
    ],
    signature: "sig_ed25519_..."
  };

  return (
    <Sheet open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <SheetContent className="w-[400px] sm:w-[540px] flex flex-col gap-0 p-0">
        <SheetHeader className="p-6 pb-2">
          <div className="flex items-center gap-2 text-action mb-1">
            <Activity className="size-4" />
            <span className="text-xs font-mono uppercase tracking-wider">System Trace</span>
          </div>
          <SheetTitle>Execution Trace</SheetTitle>
          <SheetDescription>
            Cryptographically verifiable record of AI reasoning and retrieval steps.
          </SheetDescription>
        </SheetHeader>
        
        <div className="px-6 pb-4">
           <div className="flex items-center gap-4 text-xs text-text-2">
              <div className="flex items-center gap-1.5">
                <Clock className="size-3.5" />
                <span>Jan 10, 10:45:00</span>
              </div>
              <div className="flex items-center gap-1.5">
                <ShieldCheck className="size-3.5 text-ok" />
                <span>Signed</span>
              </div>
              <Badge variant="outline" className="font-mono text-[10px] h-5">
                {traceData.id}
              </Badge>
           </div>
        </div>

        <Separator />

        <ScrollArea className="flex-1">
          <div className="p-6">
            <div className="rounded-md border border-border bg-surface-2 p-4 font-mono text-xs overflow-x-auto">
               <pre className="text-text-2">
                 {JSON.stringify(traceData, null, 2)}
               </pre>
            </div>
          </div>
        </ScrollArea>
        
        <div className="p-4 border-t border-border bg-surface-1">
          <div className="flex items-center gap-2 text-xs text-text-3">
            <FileJson className="size-4" />
            <span>Raw JSON export available in Evidence pack.</span>
          </div>
        </div>
      </SheetContent>
    </Sheet>
  );
}
