"use client"

import * as React from "react";
import { cn } from "@/lib/utils";
import { ScrollArea } from "@/components/atoms/scroll-area";
import { Button } from "@/components/atoms/button";
import { Textarea } from "@/components/atoms/textarea";
import { Separator } from "@/components/atoms/separator";
import { Badge } from "@/components/atoms/badge";
import { Bot, Sparkles, Send, ThumbsUp, ThumbsDown, FileText } from "lucide-react";
import { CitationPopover } from "@/components/molecules/citation-popover";

interface AIAssistantPanelProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

export function AIAssistantPanel({ className, ...props }: AIAssistantPanelProps) {
  const [prompt, setPrompt] = React.useState("");

  return (
    <div className={cn("flex flex-col h-full bg-surface-1 border-l border-border", className)} {...props}>
      <div className="flex items-center justify-between p-2 border-b border-border h-10 shrink-0">
        <div className="flex items-center gap-2 px-2">
          <Bot className="size-4 text-action" />
          <span className="text-xs font-bold text-text-2 uppercase tracking-wider">Assistant</span>
        </div>
        <Badge variant="outline" className="text-[10px] h-5 bg-surface-2">
          GPT-4
        </Badge>
      </div>

      <ScrollArea className="flex-1">
        <div className="p-4 space-y-6">
          {/* Welcome / Context */}
          <div className="space-y-2">
            <div className="flex items-start gap-3">
              <div className="size-8 rounded-full bg-action/10 flex items-center justify-center shrink-0">
                <Sparkles className="size-4 text-action" />
              </div>
              <div className="space-y-1">
                <p className="text-sm font-medium">Ready to help.</p>
                <p className="text-xs text-text-2">
                  I have context on <span className="text-text font-medium">12 files</span> and <span className="text-text font-medium">45 events</span> in this case.
                </p>
              </div>
            </div>
          </div>

          {/* Previous Interaction (Mock) */}
          <div className="space-y-3">
            <div className="flex justify-end">
              <div className="bg-surface-2 border border-border rounded-lg rounded-tr-none px-3 py-2 max-w-[85%]">
                <p className="text-xs">Summarize the witness statement from yesterday.</p>
              </div>
            </div>

            <div className="flex items-start gap-3">
              <div className="size-8 rounded-full bg-action/10 flex items-center justify-center shrink-0">
                <Bot className="size-4 text-action" />
              </div>
              <div className="space-y-2 max-w-[90%]">
                <div className="border border-border rounded-lg rounded-tl-none p-3 bg-surface-1">
                  <p className="text-xs leading-relaxed">
                    The witness (Mr. Doe) stated he arrived at the North Entrance at approx. <strong>09:45 AM</strong>. He observed a blue sedan{" "}
                    <CitationPopover 
                      sourceId="doc_123" 
                      sourceName="interview_transcript_01.pdf" 
                      quote="I saw a blue sedan speeding out the north gate right around quarter to ten." 
                      page={3}
                    >
                      [1]
                    </CitationPopover>{" "}
                    leaving the premises at high speed.
                  </p>
                  
                  {/* Citations */}
                  <div className="mt-3 pt-2 border-t border-border/50">
                    <div className="flex items-center gap-1 text-[10px] text-text-2 uppercase tracking-wider font-semibold mb-1">
                      <FileText className="size-3" />
                      Sources
                    </div>
                    <div className="flex flex-col gap-1">
                      <Button variant="ghost" className="h-6 justify-start px-1.5 text-[10px] text-text-2 hover:text-action w-full truncate">
                        <span className="bg-surface-2 px-1 rounded mr-1.5 text-text font-mono">1</span>
                        interview_transcript_01.pdf (Lines 42-45)
                      </Button>
                    </div>
                  </div>
                </div>
                
                {/* Feedback Actions */}
                <div className="flex items-center gap-2 pl-1">
                  <Button variant="ghost" size="icon" className="h-6 w-6">
                    <ThumbsUp className="size-3 text-text-3" />
                  </Button>
                  <Button variant="ghost" size="icon" className="h-6 w-6">
                    <ThumbsDown className="size-3 text-text-3" />
                  </Button>
                  <div className="flex-1" />
                  <Button variant="ghost" size="sm" className="h-6 text-[10px] px-2">
                    Copy
                  </Button>
                  <Button variant="ghost" size="sm" className="h-6 text-[10px] px-2 text-action">
                    Save as Note
                  </Button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </ScrollArea>

      {/* Input Area */}
      <div className="p-3 bg-surface-1 border-t border-border">
        <div className="relative">
          <Textarea 
            value={prompt}
            onChange={(e) => setPrompt(e.target.value)}
            placeholder="Ask about this case..."
            className="min-h-[80px] resize-none pr-10 pb-8 bg-surface-2"
          />
          <div className="absolute bottom-2 right-2 flex items-center gap-2">
            <span className="text-[10px] text-text-3">Press ⌘+Enter</span>
            <Button size="icon" className="h-6 w-6 rounded-full">
              <Send className="size-3" />
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
