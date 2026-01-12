"use client";

import * as React from "react";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/atoms/popover";
import { Button } from "@/components/atoms/button";
import { ExternalLink, Quote } from "lucide-react";

interface CitationPopoverProps {
  children: React.ReactNode;
  sourceId: string;
  sourceName: string;
  quote: string;
  page?: number;
}

export function CitationPopover({ children, sourceId, sourceName, quote, page }: CitationPopoverProps) {
  return (
    <Popover>
      <PopoverTrigger asChild>
        <span className="cursor-pointer border-b border-dashed border-action text-action hover:bg-action/10 transition-colors inline-flex items-center gap-0.5">
          {children}
        </span>
      </PopoverTrigger>
      <PopoverContent className="w-80 p-0" side="top" align="start">
        <div className="p-3 bg-surface-2 border-b border-border flex items-start gap-3">
          <Quote className="size-4 text-text-3 shrink-0 mt-0.5" />
          <p className="text-sm italic text-text-2 leading-relaxed">
            "{quote}"
          </p>
        </div>
        <div className="p-2 bg-surface-1 flex items-center justify-between">
          <div className="flex flex-col px-2">
            <span className="text-xs font-medium text-text">{sourceName}</span>
            {page && <span className="text-[10px] text-text-3 font-mono">Page {page} • ID: {sourceId}</span>}
          </div>
          <Button size="sm" variant="ghost" className="h-7 text-xs">
            <ExternalLink className="mr-1.5 size-3" />
            Open
          </Button>
        </div>
      </PopoverContent>
    </Popover>
  );
}
