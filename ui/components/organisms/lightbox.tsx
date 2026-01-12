"use client";

import * as React from "react";
import { Dialog, DialogContent, DialogClose, DialogTitle, DialogDescription } from "@/components/atoms/dialog";
import { Button } from "@/components/atoms/button";
import { X, ZoomIn, ZoomOut, Download } from "lucide-react";
import Image from "next/image";

interface LightboxProps {
  isOpen: boolean;
  onClose: () => void;
  src: string;
  alt: string;
  metadata?: {
    filename: string;
    size: string;
    hash: string;
  };
}

export function Lightbox({ isOpen, onClose, src, alt, metadata }: LightboxProps) {
  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="max-w-[95vw] max-h-[95vh] w-full h-full p-0 gap-0 bg-black/95 border-none duration-0">
        <DialogTitle className="sr-only">Viewing {metadata?.filename || alt}</DialogTitle>
        <DialogDescription className="sr-only">Full screen view of evidence</DialogDescription>
        
        {/* Toolbar */}
        <div className="absolute top-0 left-0 right-0 h-14 bg-gradient-to-b from-black/80 to-transparent z-50 flex items-center justify-between px-4">
          <div className="flex flex-col text-white/90">
            <span className="text-sm font-medium">{metadata?.filename || "Image View"}</span>
            {metadata && (
              <span className="text-[10px] font-mono opacity-70">
                {metadata.size} • {metadata.hash}
              </span>
            )}
          </div>
          
          <div className="flex items-center gap-2">
            <Button variant="ghost" size="icon" className="text-white hover:bg-white/10 hover:text-white">
              <Download className="size-5" />
            </Button>
            <DialogClose asChild>
              <Button variant="ghost" size="icon" className="text-white hover:bg-white/10 hover:text-white" onClick={onClose}>
                <X className="size-6" />
              </Button>
            </DialogClose>
          </div>
        </div>

        {/* Image Container */}
        <div className="relative w-full h-full flex items-center justify-center p-4">
            {/* Note: In a real app, use Next.js Image with proper loader or standard img tag if src is external/blob */}
            {/* Using img for simplicity in this mock context unless we have real assets */}
            <img 
              src={src} 
              alt={alt}
              className="max-w-full max-h-full object-contain"
            />
        </div>

        {/* Bottom Controls */}
        <div className="absolute bottom-0 left-0 right-0 h-14 bg-gradient-to-t from-black/80 to-transparent z-50 flex items-center justify-center pointer-events-none">
          <div className="flex items-center gap-4 pointer-events-auto bg-black/50 rounded-full px-4 py-1.5 backdrop-blur-sm border border-white/10">
            <Button variant="ghost" size="icon" className="h-8 w-8 text-white hover:bg-white/10">
              <ZoomOut className="size-4" />
            </Button>
            <span className="text-xs text-white/80 font-mono">100%</span>
            <Button variant="ghost" size="icon" className="h-8 w-8 text-white hover:bg-white/10">
              <ZoomIn className="size-4" />
            </Button>
          </div>
        </div>

      </DialogContent>
    </Dialog>
  );
}
