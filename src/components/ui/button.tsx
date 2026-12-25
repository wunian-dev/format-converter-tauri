import * as React from "react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const buttonVariants = cva(
  "inline-flex select-none items-center justify-center gap-2 whitespace-nowrap rounded-full text-[13.5px] font-medium transition-[transform,background-color,color,box-shadow,border-color] duration-200 ease-swift active:scale-[0.985] disabled:pointer-events-none disabled:border-transparent disabled:bg-ink/[0.055] disabled:text-ink/28 disabled:opacity-100 disabled:shadow-none",
  {
    variants: {
      variant: {
        lime: "bg-lime text-ink shadow-lift hover:bg-lime-deep",
        ink: "bg-charcoal text-paper hover:bg-charcoal-2",
        outline:
          "border border-ink/12 bg-white/70 text-ink hover:border-ink/20 hover:bg-white",
        ghost: "text-ink/70 hover:bg-ink/[0.06] hover:text-ink",
        onDark: "bg-white/10 text-paper hover:bg-white/16",
        onLime: "bg-ink text-lime hover:bg-charcoal",
      },
      size: {
        sm: "h-8 px-3 text-[12.5px]",
        md: "h-10 px-4",
        lg: "h-12 px-6 text-[14.5px]",
        icon: "h-9 w-9 rounded-full",
        iconSm: "h-7 w-7 rounded-full",
      },
    },
    defaultVariants: { variant: "outline", size: "md" },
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
        ref={ref}
        className={cn(buttonVariants({ variant, size }), className)}
        {...props}
      />
    );
  }
);
Button.displayName = "Button";

export { Button, buttonVariants };
