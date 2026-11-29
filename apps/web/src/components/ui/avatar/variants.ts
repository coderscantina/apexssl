import { cva, type VariantProps } from 'class-variance-authority'

export const avatarVariants = cva(
  'grid shrink-0 place-items-center overflow-clip rounded-full bg-fill font-bold text-primary select-none',
  {
    variants: {
      size: {
        sm: 'size-control-sm text-xs',
        default: 'size-control text-sm',
        lg: 'size-control-lg text-lg',
      },
    },
    defaultVariants: {
      size: 'default',
    },
  }
)

export type AvatarVariants = VariantProps<typeof avatarVariants>
