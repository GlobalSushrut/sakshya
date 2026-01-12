"use client";

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { EventRow } from "@/components/molecules/card-event-row";
import { Input } from "@/components/atoms/input";
import { Button } from "@/components/atoms/button";
import { Filter, SlidersHorizontal, Loader2, AlertCircle } from "lucide-react";
import { useCaseWorkspace } from "@/lib/context/case-workspace-context";

interface TimelinePanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

function formatTime(dateStr: string): string {
  const date = new Date(dateStr);
  return date.toLocaleTimeString("en-US", { hour: "2-digit", minute: "2-digit", hour12: false });
}

function formatDateHeader(dateStr: string): string {
  const date = new Date(dateStr);
  const today = new Date();
  const yesterday = new Date(today);
  yesterday.setDate(yesterday.getDate() - 1);

  if (date.toDateString() === today.toDateString()) {
    return `Today, ${date.toLocaleDateString("en-US", { month: "short", day: "numeric" })}`;
  }
  if (date.toDateString() === yesterday.toDateString()) {
    return `Yesterday, ${date.toLocaleDateString("en-US", { month: "short", day: "numeric" })}`;
  }
  return date.toLocaleDateString("en-US", { weekday: "short", month: "short", day: "numeric" });
}

function getEventType(eventType: string): "note" | "file" | "milestone" | "ai" | "message" {
  if (eventType.includes("Note")) return "note";
  if (eventType.includes("Object") || eventType.includes("Evidence")) return "file";
  if (eventType.includes("Milestone") || eventType.includes("Version") || eventType.includes("Case")) return "milestone";
  if (eventType.includes("AI") || eventType.includes("Agent")) return "ai";
  if (eventType.includes("Communication")) return "message";
  return "note";
}

function getActorType(recordedBy: string): "human" | "ai" | "system" {
  if (recordedBy.toLowerCase().includes("bot") || recordedBy.toLowerCase().includes("agent")) return "ai";
  if (recordedBy.toLowerCase().includes("system") || recordedBy.toLowerCase().includes("kernel")) return "system";
  return "human";
}

export function TimelinePanel({ className, ...props }: TimelinePanelProps) {
  const { events, isLoadingEvents, eventsError, setSelectedEventId } = useCaseWorkspace();
  const [filter, setFilter] = React.useState("");

  const filteredEvents = React.useMemo(() => {
    if (!filter) return events;
    const lowerFilter = filter.toLowerCase();
    return events.filter(
      (e) =>
        e.event_type.toLowerCase().includes(lowerFilter) ||
        e.recorded_by.toLowerCase().includes(lowerFilter) ||
        JSON.stringify(e.payload).toLowerCase().includes(lowerFilter)
    );
  }, [events, filter]);

  const groupedEvents = React.useMemo(() => {
    const groups: Record<string, typeof events> = {};
    for (const event of filteredEvents) {
      const dateKey = new Date(event.recorded_at).toDateString();
      if (!groups[dateKey]) groups[dateKey] = [];
      groups[dateKey].push(event);
    }
    return Object.entries(groups).sort(([a], [b]) => new Date(b).getTime() - new Date(a).getTime());
  }, [filteredEvents]);

  return (
    <div className={cn("flex flex-col h-full bg-surface-1", className)} {...props}>
      <div className="flex items-center gap-2 p-2 border-b border-border h-10 shrink-0">
        <Input 
          placeholder="Filter events..." 
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          className="h-7 text-xs bg-surface-2 border-transparent focus:bg-bg focus:border-action"
        />
        <Button variant="ghost" size="icon" className="h-7 w-7 text-text-2">
          <Filter className="size-3.5" />
        </Button>
        <Button variant="ghost" size="icon" className="h-7 w-7 text-text-2">
          <SlidersHorizontal className="size-3.5" />
        </Button>
      </div>

      {isLoadingEvents ? (
        <div className="flex-1 flex items-center justify-center">
          <Loader2 className="size-6 animate-spin text-text-3" />
        </div>
      ) : eventsError ? (
        <div className="flex-1 flex flex-col items-center justify-center text-text-3">
          <AlertCircle className="size-6 mb-2" />
          <span className="text-sm">Failed to load timeline</span>
        </div>
      ) : groupedEvents.length === 0 ? (
        <div className="flex-1 flex flex-col items-center justify-center text-text-3">
          <span className="text-sm">No events yet</span>
          <span className="text-xs mt-1">Add evidence or notes to start the timeline</span>
        </div>
      ) : (
        <ScrollArea className="flex-1">
          <div className="flex flex-col">
            {groupedEvents.map(([dateKey, dayEvents]) => (
              <React.Fragment key={dateKey}>
                <div className="sticky top-0 z-10 bg-surface-1/95 backdrop-blur border-b border-border px-3 py-1.5 text-xs font-semibold text-text-2 uppercase tracking-wider flex items-center justify-between">
                  <span>{formatDateHeader(dayEvents[0].recorded_at)}</span>
                  <span className="font-mono font-normal opacity-50">{dayEvents.length} Events</span>
                </div>
                {dayEvents.map((event) => (
                  <div key={event.id} onClick={() => setSelectedEventId(event.id)} className="cursor-pointer">
                    <EventRow 
                      time={formatTime(event.recorded_at)}
                      actor={getActorType(event.recorded_by)}
                      actorName={event.recorded_by}
                      action={event.event_type}
                      summary={typeof event.payload === "object" ? JSON.stringify(event.payload).slice(0, 100) : String(event.payload)}
                      type={getEventType(event.event_type)}
                    />
                  </div>
                ))}
              </React.Fragment>
            ))}
          </div>
        </ScrollArea>
      )}
    </div>
  );
}
