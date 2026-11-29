import { cva, type VariantProps } from 'class-variance-authority'

export const buttonVariants = cva(
  'inline-flex shrink-0 cursor-pointer items-center justify-center gap-2.5 font-semibold whitespace-nowrap transition-colors select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50 motion-safe:duration-100 [&_svg]:pointer-events-none [&_svg]:size-5 [&_svg]:shrink-0',
  {
    variants: {
      variant: {
        /** The one action a screen leads with. */
        accent: 'bg-accent text-accent-foreground hover:bg-accent-hover',
        /** Every other action. */
        default: 'bg-fill text-primary hover:bg-fill-strong data-[state=open]:bg-fill-strong',
        ghost: 'text-primary hover:bg-fill data-[state=open]:bg-fill',
        outline: 'border border-hairline bg-card text-primary hover:bg-fill',
        problem: 'bg-problem text-problem-foreground hover:bg-problem-hover',
        /** For a button on an accent or problem block: it inverts, so the label keeps its contrast. */
        'on-accent': 'bg-accent-foreground text-accent hover:bg-accent-foreground/90',
        'on-problem': 'bg-problem-foreground text-problem hover:bg-problem-foreground/90',
        link: 'px-0! text-primary underline-offset-4 hover:underline',
      },
      size: {
        sm: 'h-control-sm rounded-md px-3 text-sm [&_svg]:size-4',
        default: 'h-control rounded-control px-4 text-lg',
        lg: 'h-control-lg rounded-control px-7 text-xl',
        icon: 'size-control rounded-control',
        'icon-sm': 'size-control-sm rounded-md [&_svg]:size-4',
      },
    },
    defaultVariants: {
      variant: 'default',
      size: 'default',
    },
  }
)

export type ButtonVariants = VariantProps<typeof buttonVariants>
