import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-[11.5px] font-medium border select-none",
  {
    variants: {
      variant: {
        neutral: "bg-subtle text-muted-foreground border-border",
        safe: "bg-safe-soft text-safe-text border-safe/25",
        warning: "bg-accent-soft text-accent-ink border-accent/25",
        danger: "bg-danger-soft text-danger-text border-danger/25",
      },
    },
    defaultVariants: {
      variant: "neutral",
    },
  }
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />;
}
