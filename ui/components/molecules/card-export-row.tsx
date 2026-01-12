import { Badge } from "@/components/atoms/badge";
import { Download, ShieldCheck, FileArchive } from "lucide-react";
import { Button } from "@/components/atoms/button";

interface ExportRowProps {
  profile: string;
  generatedAt: string;
  sealHash: string;
  verified: boolean;
}

export function ExportRow({ profile, generatedAt, sealHash, verified }: ExportRowProps) {
  return (
    <div className="flex items-center justify-between p-3 border-b border-border hover:bg-surface-2 transition-colors group">
      <div className="flex items-center gap-4">
        <div className="p-2 rounded-sm bg-surface-2 text-text-2">
          <FileArchive className="size-4" />
        </div>
        <div className="flex flex-col">
          <span className="text-sm font-medium text-text">{profile}</span>
          <div className="flex items-center gap-2 text-xs text-text-3 font-mono">
            <span>{generatedAt}</span>
            <span>•</span>
            <span className="truncate max-w-[100px]">{sealHash}</span>
          </div>
        </div>
      </div>
      
      <div className="flex items-center gap-4">
        {verified && (
          <Badge variant="verified" className="h-6 gap-1">
            <ShieldCheck className="size-3" />
            Verified
          </Badge>
        )}
        <Button variant="ghost" size="sm" className="h-8">
          <Download className="mr-2 size-3.5" />
          Download
        </Button>
      </div>
    </div>
  )
}
