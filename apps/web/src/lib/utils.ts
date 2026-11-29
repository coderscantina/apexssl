import { clsx, type ClassValue } from 'clsx'
import { extendTailwindMerge } from 'tailwind-merge'

/** The token names of `assets/css/tokens.css`. Unknown, `text-title` would count as a color. */
const twMerge = extendTailwindMerge({
  extend: {
    theme: {
      text: ['title', 'display', 'hero'],
      spacing: ['control-sm', 'control', 'control-lg', 'header', 'table-head', 'table-row', 'table-row-stacked'],
      radius: ['control', 'panel'],
      shadow: ['segment', 'float'],
      container: ['page'],
    },
  },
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
