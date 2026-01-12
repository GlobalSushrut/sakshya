import { FileText, FileImage, FileAudio, FileVideo, FileCode } from "lucide-react";

interface EvidenceCardProps {
  name: string;
  type: "doc" | "image" | "audio" | "video" | "code" | "other";
  size: string;
  hash: string;
  selected?: boolean;
}

export function EvidenceCard({ name, type, size, hash, selected }: EvidenceCardProps) {
  const getIcon = () => {
    switch (type) {
      case "doc": return <FileText className="size-4" />;
      case "image": return <FileImage className="size-4" />;
      case "audio": return <FileAudio className="size-4" />;
      case "video": return <FileVideo className="size-4" />;
      case "code": return <FileCode className="size-4" />;
      default: return <FileText className="size-4" />;
    }
  };

  return (
    <div 
      className={`
        flex items-center gap-3 p-2 rounded-sm border cursor-pointer select-none transition-colors
        ${selected 
          ? "bg-action/10 border-action text-text" 
          : "bg-surface-1 border-border text-text hover:bg-surface-2 hover:border-text-3"
        }
      `}
    >
      <div className={`p-2 rounded-sm ${selected ? "text-action" : "text-text-2"}`}>
        {getIcon()}
      </div>
      
      <div className="flex flex-col min-w-0 flex-1">
        <span className="text-sm font-medium truncate">{name}</span>
        <div className="flex items-center gap-2 text-xs text-text-3 font-mono">
          <span>{size}</span>
          <span className="truncate max-w-[80px]">{hash}</span>
        </div>
      </div>
    </div>
  )
}
