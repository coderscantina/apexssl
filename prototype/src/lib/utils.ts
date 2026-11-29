import { clsx, type ClassValue } from 'clsx'
import { extendTailwindMerge } from 'tailwind-merge'

/** Round 3's named sizes and radii (`bold.css`), so `text-body` merges as a size, not a color. */
const twMerge = extendTailwindMerge({
  extend: { theme: { text: ['body', 'title', 'display', 'hero'], radius: ['block', 'field'], 'font-weight': ['heading'] } },
})

/** clsx plus tailwind-merge, so `cn('p-2', 'p-4')` renders one padding, not both. */
export const cn = (...inputs: ClassValue[]): string => twMerge(clsx(inputs))

/** Up to two uppercase initials of a display name: "Mike Wallner" gives "MW". */
export const initials = (name: string): string =>
  name
    .split(' ')
    .slice(0, 2)
    .map((part) => part.charAt(0).toUpperCase())
    .join('')
