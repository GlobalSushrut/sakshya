import * as React from "react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-sm text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-action disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        default:
          "bg-surface-1 text-text border border-border hover:bg-surface-2 hover:text-text",
        primary:
          "border border-action/50 text-action hover:bg-action/10 hover:border-action",
        destructive:
          "border border-error/50 text-error hover:bg-error/10 hover:border-error",
        outline:
          "border border-border bg-transparent hover:bg-surface-2 text-text",
        ghost: "hover:bg-surface-2 hover:text-text",
        link: "text-text underline-offset-4 hover:underline",
        icon: "h-8 w-8 p-0 border-none hover:bg-surface-2 text-text-2 hover:text-text",
      },
      size: {
        default: "h-8 px-3 py-1",
        sm: "h-7 rounded-sm px-2 text-xs",
        lg: "h-9 rounded-sm px-4",
        icon: "h-8 w-8",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  }
);

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {
  asChild?: boolean;
}

const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, asChild = false, ...props }, ref) => {
    const Comp = asChild ? Slot : "button";
    return (
      <Comp
        className={cn(buttonVariants({ variant, size, className }))}
        ref={ref}
        {...props}
      />
    );
  }
);
Button.displayName = "Button";

export { Button, buttonVariants };
