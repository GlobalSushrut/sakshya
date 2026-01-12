import { Badge } from "@/components/atoms/badge";
import { Database, FileText } from "lucide-react";

interface DecisionItemProps {
  title: string;
  status: "pending" | "approved" | "rejected";
  evidenceCount: number;
}

export function DecisionItem({ title, status, evidenceCount }: DecisionItemProps) {
  return (
    <div className="flex flex-col gap-2 p-3 rounded-sm border border-border bg-surface-1 hover:bg-surface-2 transition-colors cursor-pointer group">
      <div className="flex items-center justify-between">
        <Badge 
          variant={status === "approved" ? "verified" : status === "rejected" ? "broken" : "pending"}
          className="uppercase tracking-wider text-[10px]"
        >
          {status}
        </Badge>
        <div className="flex items-center gap-1 text-xs text-text-3">
          <FileText className="size-3" />
          <span>{evidenceCount}</span>
        </div>
      </div>
      
      <div className="flex items-start gap-2">
        <Database className="size-4 text-text-2 mt-0.5 shrink-0" />
        <span className="text-sm font-medium text-text group-hover:text-action leading-tight">
          {title}
        </span>
      </div>
    </div>
  )
}
