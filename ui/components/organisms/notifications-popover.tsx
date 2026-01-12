"use client";

import * as React from "react";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Button } from "@/components/atoms/button";
import { Badge } from "@/components/atoms/badge";
import { 
  Popover, 
  PopoverContent, 
  PopoverTrigger 
} from "@/components/atoms/popover";
import { Bell, Check, Info, ShieldAlert, FileText } from "lucide-react";
import { cn } from "@/lib/utils";

interface NotificationItemProps {
  title: string;
  description: string;
  time: string;
  read?: boolean;
  type?: "info" | "warning" | "success" | "file";
}

function NotificationItem({ title, description, time, read, type = "info" }: NotificationItemProps) {
  return (
    <div className={cn(
      "flex items-start gap-3 p-3 text-sm transition-colors hover:bg-surface-2 cursor-pointer relative",
      !read && "bg-surface-2/50"
    )}>
      {!read && (
        <div className="absolute left-0 top-3 h-2 w-2 -translate-x-1 rounded-full bg-action" />
      )}
      
      <div className={cn("mt-0.5 shrink-0 rounded-full p-1", 
        type === "warning" ? "text-error bg-error/10" : 
        type === "success" ? "text-ok bg-ok/10" : 
        "text-action bg-action/10"
      )}>
        {type === "warning" ? <ShieldAlert className="size-3.5" /> :
         type === "success" ? <Check className="size-3.5" /> :
         type === "file" ? <FileText className="size-3.5" /> :
         <Info className="size-3.5" />}
      </div>
      
      <div className="flex-1 space-y-1">
        <p className="font-medium leading-none text-text">{title}</p>
        <p className="text-xs text-text-2 leading-relaxed">{description}</p>
        <p className="text-[10px] text-text-3 font-mono pt-1">{time}</p>
      </div>
    </div>
  );
}

export function NotificationsPopover() {
  const [isOpen, setIsOpen] = React.useState(false);
  const [hasUnread, setHasUnread] = React.useState(true);

  return (
    <Popover open={isOpen} onOpenChange={setIsOpen}>
      <PopoverTrigger asChild>
        <Button variant="ghost" size="icon" className="relative text-text-2 hover:text-text">
          <Bell className="size-5" />
          {hasUnread && (
            <span className="absolute top-2 right-2 size-2 rounded-full bg-error border border-bg" />
          )}
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-80 p-0" align="end">
        <div className="flex items-center justify-between px-4 py-3 border-b border-border">
          <h4 className="font-semibold text-sm">Notifications</h4>
          <Button 
            variant="ghost" 
            size="sm" 
            className="h-auto p-0 text-xs text-text-3 hover:text-action"
            onClick={() => setHasUnread(false)}
          >
            Mark all read
          </Button>
        </div>
        
        <ScrollArea className="h-[300px]">
          <div className="flex flex-col">
            <NotificationItem 
              title="Key Rotation Pending"
              description="Your signing key expires in 5 days. Please rotate it soon."
              time="Just now"
              type="warning"
              read={false}
            />
            <NotificationItem 
              title="Evidence Verified"
              description="scene_photo_01.jpg integrity check passed."
              time="10 mins ago"
              type="success"
              read={false}
            />
            <NotificationItem 
              title="New Case Assigned"
              description="You have been assigned to Case #103."
              time="2 hours ago"
              type="info"
              read={true}
            />
             <NotificationItem 
              title="Export Completed"
              description="Case #099 export is ready for download."
              time="Yesterday"
              type="file"
              read={true}
            />
          </div>
        </ScrollArea>
        
        <div className="p-2 border-t border-border bg-surface-2/50">
          <Button variant="ghost" className="w-full h-8 text-xs justify-center">
            View Archive
          </Button>
        </div>
      </PopoverContent>
    </Popover>
  );
}
