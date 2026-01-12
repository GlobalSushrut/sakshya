"use client"

import * as React from "react";
import { cn } from "@/lib/utils";
import { Button } from "@/components/atoms/button";
import { Input } from "@/components/atoms/input";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/atoms/dropdown-menu";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/atoms/avatar";
import { ChevronRight, Search, Menu, Lock, Unlock } from "lucide-react";
import { NotificationsPopover } from "@/components/organisms/notifications-popover";

interface TopbarProps extends React.HTMLAttributes<HTMLDivElement> {
  className?: string;
}

import { useRouter } from "next/navigation";
import {
  getOperatorProfile,
  getSecurityMode,
  getSessionUnlockUntil,
  isSessionUnlocked,
  lockSession,
  unlockSession,
  defaultSessionDurationMs,
} from "@/lib/security";

export function Topbar({ className, ...props }: TopbarProps) {
  const router = useRouter();

  const [tick, setTick] = React.useState(0);

  React.useEffect(() => {
    const t = window.setInterval(() => setTick((x) => x + 1), 30_000);
    return () => window.clearInterval(t);
  }, []);

  const mode = getSecurityMode();
  const operator = getOperatorProfile();
  const unlocked = isSessionUnlocked();
  const unlockUntil = getSessionUnlockUntil();

  const unlockLabel = React.useMemo(() => {
    if (!unlocked || !unlockUntil) return "Locked";
    const remainingMs = Math.max(0, unlockUntil - Date.now());
    const remainingMin = Math.round(remainingMs / 60000);
    if (remainingMin <= 1) return "Unlocked (expires soon)";
    if (remainingMin < 60) return `Unlocked (${remainingMin}m)`;
    const hrs = Math.round(remainingMin / 60);
    return `Unlocked (${hrs}h)`;
  }, [unlocked, unlockUntil, tick]);

  return (
    <div
      className={cn(
        "flex h-14 items-center justify-between border-b border-border bg-surface-1 px-4 text-text",
        className
      )}
      {...props}
    >
      {/* Left: Breadcrumbs / Mobile Menu */}
      <div className="flex items-center gap-4">
        <Button variant="ghost" size="icon" className="md:hidden">
          <Menu className="size-5" />
        </Button>
        
        <div className="hidden md:flex items-center gap-2 text-sm">
          <span className="font-semibold text-text-2">SĀKSHYA</span>
          <ChevronRight className="size-4 text-text-3" />
          <span className="font-medium text-text">Cases</span>
          <ChevronRight className="size-4 text-text-3" />
          <span className="font-medium text-text">Case #102</span>
        </div>
      </div>

      {/* Center: Omni-Search */}
      <div className="flex-1 max-w-md mx-4">
        <div className="relative">
          <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 size-4 text-text-3" />
          <Input 
            placeholder="Search cases, files, events... (Cmd+K)" 
            className="pl-9 bg-bg border-border focus-visible:ring-action"
          />
        </div>
      </div>

      {/* Right: Actions & User */}
      <div className="flex items-center gap-2">
        <NotificationsPopover />

        <Button
          variant={unlocked ? "outline" : "default"}
          size="sm"
          className="h-8 text-xs"
          onClick={() => {
            if (unlocked) {
              lockSession();
              setTick((x) => x + 1);
              return;
            }
            const ok = window.prompt(
              mode === "individual"
                ? "Enter passphrase to unlock signing for this session"
                : "Enter passphrase to unlock signing (organization mode)"
            );
            if (!ok) return;
            unlockSession(defaultSessionDurationMs(mode));
            setTick((x) => x + 1);
          }}
          title={mode === "individual" ? "Unlock once per session" : "Strict unlock (shorter session)"}
        >
          {unlocked ? <Unlock className="mr-2 size-3.5" /> : <Lock className="mr-2 size-3.5" />}
          {unlockLabel}
        </Button>
        
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" className="relative h-8 w-8 rounded-full">
              <Avatar className="h-8 w-8 border border-border">
                <AvatarImage src="/avatars/01.png" alt="@shadcn" />
                <AvatarFallback>OK</AvatarFallback>
              </Avatar>
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent className="w-56" align="end" forceMount>
            <DropdownMenuLabel className="font-normal">
              <div className="flex flex-col space-y-1">
                <p className="text-sm font-medium leading-none">
                  {operator.display_name || "Operator"}
                </p>
                <p className="text-xs leading-none text-text-2">
                  {operator.identifier || "not configured"}
                </p>
              </div>
            </DropdownMenuLabel>
            <DropdownMenuSeparator />
            <DropdownMenuItem onClick={() => router.push("/settings")}>Settings</DropdownMenuItem>
            <DropdownMenuItem onClick={() => router.push("/settings")}>Keys</DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem className="text-error focus:text-error">
              <span
                onClick={() => {
                  lockSession();
                  router.push("/login");
                }}
              >
                Log out
              </span>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>
  );
}
