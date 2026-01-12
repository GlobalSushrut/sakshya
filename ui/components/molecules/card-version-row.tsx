import { Badge } from "@/components/atoms/badge";
import { Avatar, AvatarFallback } from "@/components/atoms/avatar";
import { GitCommit, ShieldCheck, Tag } from "lucide-react";

interface VersionRowProps {
  versionId: string;
  message: string;
  author: string;
  timestamp: string;
  hash: string;
  tags?: string[];
  isSigned?: boolean;
}

export function VersionRow({ versionId, message, author, timestamp, hash, tags, isSigned }: VersionRowProps) {
  return (
    <div className="flex items-start gap-3 p-3 border-b border-border hover:bg-surface-2 transition-colors group cursor-pointer">
      <div className="pt-1 text-text-3">
        <GitCommit className="size-4" />
      </div>
      
      <div className="flex-1 min-w-0 space-y-1">
        <div className="flex items-center gap-2">
          <span className="text-sm font-medium text-text">{message}</span>
          {tags?.map(tag => (
            <Badge key={tag} variant="outline" className="h-5 px-1.5 text-[10px] gap-1">
              <Tag className="size-3" />
              {tag}
            </Badge>
          ))}
        </div>
        
        <div className="flex items-center gap-3 text-xs text-text-2">
          <div className="flex items-center gap-1.5">
            <Avatar className="h-4 w-4">
              <AvatarFallback className="text-[8px] bg-surface-3">{author.substring(0, 2).toUpperCase()}</AvatarFallback>
            </Avatar>
            <span>{author}</span>
          </div>
          <span className="text-text-3">•</span>
          <span>{timestamp}</span>
          <span className="text-text-3">•</span>
          <span className="font-mono text-text-3">{versionId}</span>
        </div>
      </div>

      {isSigned && (
        <div className="text-ok" title="Signed & Verified">
          <ShieldCheck className="size-4" />
        </div>
      )}
    </div>
  )
}
