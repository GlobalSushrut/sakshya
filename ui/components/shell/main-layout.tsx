import * as React from "react";
import { cn } from "@/lib/utils";
import { Topbar } from "@/components/shell/topbar";
import { Sidebar } from "@/components/shell/sidebar";
import { Footer } from "@/components/shell/footer";

interface MainLayoutProps extends React.HTMLAttributes<HTMLDivElement> {
  children: React.ReactNode;
}

export function MainLayout({ className, children, ...props }: MainLayoutProps) {
  return (
    <div
      className={cn("flex h-screen w-full flex-col bg-bg text-text overflow-hidden", className)}
      {...props}
    >
      {/* Top Bar (Fixed Height) */}
      <Topbar className="shrink-0 z-20" />

      {/* Middle Section (Sidebar + Content) */}
      <div className="flex flex-1 overflow-hidden">
        {/* Sidebar (Fixed Width, Scrollable internally) */}
        <Sidebar className="hidden md:flex shrink-0 w-[240px] z-10" />

        {/* Main Content Area (Dynamic) */}
        <main className="flex-1 relative flex flex-col min-w-0 overflow-hidden bg-bg">
           {children}
        </main>
      </div>

      {/* Footer (Fixed Height) */}
      <Footer className="shrink-0 z-20" />
    </div>
  );
}
