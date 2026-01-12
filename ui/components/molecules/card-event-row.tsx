import { Badge } from "@/components/atoms/badge";
import { User, Bot, FileText, MessageSquare, Flag } from "lucide-react";

interface EventRowProps {
  time: string;
  actor: "human" | "ai" | "system";
  actorName: string;
  action: string;
  summary: string;
  type: "note" | "file" | "message" | "milestone" | "ai";
}

export function EventRow({ time, actor, actorName, action, summary, type }: EventRowProps) {
  const getIcon = () => {
    switch (type) {
      case "note": return <FileText className="size-3.5" />;
      case "file": return <FileText className="size-3.5" />; // Maybe different icon for file vs note
      case "message": return <MessageSquare className="size-3.5" />;
      case "milestone": return <Flag className="size-3.5" />;
      case "ai": return <Bot className="size-3.5" />;
      default: return <FileText className="size-3.5" />;
    }
  };

  return (
    <div className="flex items-start gap-3 p-3 border-b border-border hover:bg-surface-2 transition-colors cursor-pointer group text-sm">
      <div className="font-mono text-text-3 text-xs w-[60px] shrink-0 pt-0.5">
        {time}
      </div>
      
      <div className="flex flex-col flex-1 gap-1">
        <div className="flex items-center gap-2">
          <Badge variant={actor === "ai" ? "pending" : "outline"} className="h-5 px-1.5 gap-1 bg-surface-2 border-border text-text-2">
            {actor === "ai" ? <Bot className="size-3" /> : <User className="size-3" />}
            <span className="text-[10px] uppercase tracking-wider">{actorName}</span>
          </Badge>
          <span className="font-medium text-text">{action}</span>
        </div>
        
        <div className="text-text-2 pl-1 border-l-2 border-border ml-1">
          {summary}
        </div>
      </div>

      <div className="text-text-3 opacity-0 group-hover:opacity-100 transition-opacity">
        {getIcon()}
      </div>
    </div>
  )
}
