import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "inline-flex items-center rounded-sm border px-2 py-0.5 text-xs font-medium transition-colors focus:outline-none focus:ring-2 focus:ring-action focus:ring-offset-2",
  {
    variants: {
      variant: {
        default:
          "border-border bg-surface-1 text-text hover:bg-surface-2",
        verified:
          "border-border bg-surface-1 text-text border-l-2 border-l-ok pl-1.5 hover:bg-surface-2",
        pending:
          "border-border bg-surface-1 text-text border-l-2 border-l-warn pl-1.5 hover:bg-surface-2",
        broken:
          "border-border bg-surface-1 text-text border-l-2 border-l-error pl-1.5 hover:bg-surface-2",
        outline: "text-text",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  }
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLDivElement>,
    VariantProps<typeof badgeVariants> {}

function Badge({ className, variant, ...props }: BadgeProps) {
  return (
    <div className={cn(badgeVariants({ variant }), className)} {...props} />
  );
}

export { Badge, badgeVariants };
