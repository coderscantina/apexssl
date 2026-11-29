import { cva, type VariantProps } from 'class-variance-authority'

export const badgeVariants = cva('inline-flex items-center gap-1.5 rounded-md font-semibold', {
  variants: {
    variant: {
      default: 'bg-fill text-primary',
      accent: 'bg-accent text-accent-foreground',
      'accent-tint': 'bg-accent-tint text-primary',
      problem: 'bg-problem text-problem-foreground',
      'problem-tint': 'bg-problem-tint text-problem-text',
      outline: 'border border-hairline text-primary',
    },
    size: {
      sm: 'px-2 py-0.5 text-xs',
      default: 'px-2.5 py-0.5 text-sm',
    },
  },
  defaultVariants: {
    variant: 'default',
    size: 'default',
  },
})

export type BadgeVariants = VariantProps<typeof badgeVariants>
