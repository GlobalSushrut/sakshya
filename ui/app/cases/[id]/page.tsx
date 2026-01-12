"use client";

import * as React from "react";
import { useParams } from "next/navigation";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/atoms/tabs";
import { TimelinePanel } from "@/components/organisms/panel-timeline";
import { EvidenceViewerPanel } from "@/components/organisms/panel-evidence-viewer";
import { InspectorPanel } from "@/components/organisms/panel-inspector";
import { NotesListPanel } from "@/components/organisms/panel-notes-list";
import { NotepadPanel } from "@/components/organisms/panel-notepad";
import { AIAssistantPanel } from "@/components/organisms/panel-ai-assistant";
import { DecisionsPanel } from "@/components/organisms/panel-decisions";
import { VersionsPanel } from "@/components/organisms/panel-versions";
import { ExportsPanel } from "@/components/organisms/panel-exports";
import { CaseOverviewPanel } from "@/components/organisms/panel-case-overview";
import { ChainOfCustodyPanel } from "@/components/organisms/panel-chain-of-custody";
import { EvidenceTagsPanel } from "@/components/organisms/panel-evidence-tags";
import { LegalHoldsPanel } from "@/components/organisms/panel-legal-holds";
import { RemindersPanel } from "@/components/organisms/panel-reminders";
import { ActionsPanel } from "@/components/organisms/panel-actions";
import { FileTreePanel } from "@/components/organisms/panel-file-tree";
import { MainLayout } from "@/components/shell/main-layout";
import { Button } from "@/components/atoms/button";
import { 
  Info, FileText, Bot, Clock, Eye, LayoutGrid, GitBranch, Share, Loader2, 
  PanelRightClose, PanelRight, FolderTree, StickyNote, Bell, Home, Zap,
  Shield, Tag, Scale
} from "lucide-react";
import { cn } from "@/lib/utils";
import { CaseWorkspaceProvider } from "@/lib/context/case-workspace-context";

function CaseWorkspaceContent() {
  const [rightPanel, setRightPanel] = React.useState<"inspector" | "notes" | "reminders" | "actions" | "ai">("inspector");
  const [isRightCollapsed, setIsRightCollapsed] = React.useState(false);
  const [isLeftCollapsed, setIsLeftCollapsed] = React.useState(false);

  return (
    <div className="flex h-full">
      {/* Left Sidebar - File Tree */}
      {!isLeftCollapsed && (
        <div className="w-64 shrink-0 border-r border-border bg-surface-1">
          <FileTreePanel />
        </div>
      )}

      {/* Main Stage */}
      <div className={cn("flex-1 min-w-0 h-full flex flex-col bg-bg", !isRightCollapsed && "border-r border-border")}>
        <Tabs defaultValue="overview" className="flex-1 flex flex-col h-full overflow-hidden">
          <div className="flex items-center justify-between border-b border-border bg-surface-1 px-2 h-10 shrink-0">
            <div className="flex items-center">
              <Button
                variant="ghost"
                size="icon"
                className="h-7 w-7 mr-1"
                onClick={() => setIsLeftCollapsed(!isLeftCollapsed)}
                title={isLeftCollapsed ? "Show Files" : "Hide Files"}
              >
                <FolderTree className="size-4" />
              </Button>
              <TabsList className="h-9 border-b-0">
                <TabsTrigger value="overview" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <Home className="mr-2 size-3.5" />
                  Overview
                </TabsTrigger>
                <TabsTrigger value="timeline" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <Clock className="mr-2 size-3.5" />
                  Timeline
                </TabsTrigger>
                <TabsTrigger value="viewer" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <Eye className="mr-2 size-3.5" />
                  Viewer
                </TabsTrigger>
                <TabsTrigger value="report" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <FileText className="mr-2 size-3.5" />
                  Report
                </TabsTrigger>
                <TabsTrigger value="board" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <LayoutGrid className="mr-2 size-3.5" />
                  Decisions
                </TabsTrigger>
                <TabsTrigger value="versions" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <GitBranch className="mr-2 size-3.5" />
                  Versions
                </TabsTrigger>
                <TabsTrigger value="exports" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <Share className="mr-2 size-3.5" />
                  Exports
                </TabsTrigger>
                <TabsTrigger value="custody" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <Shield className="mr-2 size-3.5" />
                  Custody
                </TabsTrigger>
                <TabsTrigger value="tags" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <Tag className="mr-2 size-3.5" />
                  Tags
                </TabsTrigger>
                <TabsTrigger value="holds" className="h-9 rounded-none border-b-2 border-transparent data-[state=active]:border-action data-[state=active]:bg-transparent px-4">
                  <Scale className="mr-2 size-3.5" />
                  Holds
                </TabsTrigger>
              </TabsList>
            </div>
            {/* Utility Panel Toggles */}
            <div className="flex items-center gap-1">
              <Button 
                variant={rightPanel === "inspector" && !isRightCollapsed ? "default" : "ghost"} 
                size="icon" 
                className="h-7 w-7"
                onClick={() => { setRightPanel("inspector"); setIsRightCollapsed(false); }}
                title="Inspector"
              >
                <Info className="size-4" />
              </Button>
              <Button 
                variant={rightPanel === "notes" && !isRightCollapsed ? "default" : "ghost"} 
                size="icon" 
                className="h-7 w-7"
                onClick={() => { setRightPanel("notes"); setIsRightCollapsed(false); }}
                title="Notes"
              >
                <StickyNote className="size-4" />
              </Button>
              <Button 
                variant={rightPanel === "reminders" && !isRightCollapsed ? "default" : "ghost"} 
                size="icon" 
                className="h-7 w-7"
                onClick={() => { setRightPanel("reminders"); setIsRightCollapsed(false); }}
                title="Reminders & Tasks"
              >
                <Bell className="size-4" />
              </Button>
              <Button 
                variant={rightPanel === "actions" && !isRightCollapsed ? "default" : "ghost"} 
                size="icon" 
                className="h-7 w-7"
                onClick={() => { setRightPanel("actions"); setIsRightCollapsed(false); }}
                title="Quick Actions"
              >
                <Zap className="size-4" />
              </Button>
              <Button 
                variant={rightPanel === "ai" && !isRightCollapsed ? "default" : "ghost"} 
                size="icon" 
                className="h-7 w-7"
                onClick={() => { setRightPanel("ai"); setIsRightCollapsed(false); }}
                title="AI Assistant"
              >
                <Bot className="size-4" />
              </Button>
              <Button 
                variant="ghost" 
                size="icon" 
                className="h-7 w-7 ml-1"
                onClick={() => setIsRightCollapsed(!isRightCollapsed)}
                title={isRightCollapsed ? "Show Panel" : "Hide Panel"}
              >
                {isRightCollapsed ? <PanelRight className="size-4" /> : <PanelRightClose className="size-4" />}
              </Button>
            </div>
          </div>
          {/* Tab Contents */}
          <div className="flex-1 overflow-hidden relative">
            <TabsContent value="overview" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <CaseOverviewPanel />
            </TabsContent>
            <TabsContent value="timeline" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <TimelinePanel />
            </TabsContent>
            <TabsContent value="viewer" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <EvidenceViewerPanel />
            </TabsContent>
            <TabsContent value="report" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <NotepadPanel className="border-l-0" />
            </TabsContent>
            <TabsContent value="board" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <DecisionsPanel />
            </TabsContent>
            <TabsContent value="versions" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <VersionsPanel />
            </TabsContent>
            <TabsContent value="exports" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <ExportsPanel />
            </TabsContent>
            <TabsContent value="custody" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <ChainOfCustodyPanel />
            </TabsContent>
            <TabsContent value="tags" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <EvidenceTagsPanel />
            </TabsContent>
            <TabsContent value="holds" className="h-full m-0 data-[state=active]:flex flex-col border-none">
              <LegalHoldsPanel />
            </TabsContent>
          </div>
        </Tabs>
      </div>

      {/* Utility Panel (Right) */}
      {!isRightCollapsed && (
        <div className="w-80 shrink-0 bg-surface-1">
          {rightPanel === "inspector" && <InspectorPanel />}
          {rightPanel === "notes" && <NotesListPanel />}
          {rightPanel === "reminders" && <RemindersPanel />}
          {rightPanel === "actions" && <ActionsPanel />}
          {rightPanel === "ai" && <AIAssistantPanel />}
        </div>
      )}
    </div>
  );
}

export default function CaseWorkspacePage() {
  const params = useParams();
  const caseId = params?.id as string;

  if (!caseId) {
    return (
      <MainLayout>
        <div className="flex items-center justify-center h-full">
          <Loader2 className="size-6 animate-spin text-text-3" />
        </div>
      </MainLayout>
    );
  }

  return (
    <MainLayout>
      <CaseWorkspaceProvider caseId={caseId}>
        <CaseWorkspaceContent />
      </CaseWorkspaceProvider>
    </MainLayout>
  );
}
