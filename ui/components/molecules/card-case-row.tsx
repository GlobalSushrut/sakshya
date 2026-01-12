import { Badge } from "@/components/atoms/badge";
import { User, Clock } from "lucide-react";

interface CaseRowProps {
  title: string;
  status: "active" | "archived" | "closed";
  owner: string;
  lastActive: string;
  id: string;
}

export function CaseRow({ title, status, owner, lastActive, id }: CaseRowProps) {
  return (
    <div className="flex items-center justify-between p-3 border-b border-border hover:bg-surface-2 transition-colors cursor-pointer group">
      <div className="flex items-center gap-4">
        <Badge variant={status === "active" ? "pending" : "default"}>
          {status}
        </Badge>
        <div className="flex flex-col">
          <span className="text-sm font-medium text-text group-hover:text-action transition-colors">
            {title}
          </span>
          <span className="text-xs text-text-3 font-mono">#{id}</span>
        </div>
      </div>
      
      <div className="flex items-center gap-6 text-xs text-text-2">
        <div className="flex items-center gap-1.5">
          <User className="size-3.5" />
          <span>{owner}</span>
        </div>
        <div className="flex items-center gap-1.5">
          <Clock className="size-3.5" />
          <span>{lastActive}</span>
        </div>
      </div>
    </div>
  )
}
