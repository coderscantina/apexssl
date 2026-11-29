import { type MessageKey, useI18n } from '@/plugins/i18n'

const { t } = useI18n()

/** A run of a sentence. `code` runs are paths and URLs, shown in mono and selectable. */
export interface Segment {
  text: string
  code: boolean
}

/** Stands in for a value while the message is filled, so the value can't be mistaken for text. */
const MARK = '\uE000'

/** Fills a message and returns it as runs, with each of `values` its own `code` run. `plain` values stay text. */
export function withCode(key: MessageKey, values: Record<string, string>, plain: Record<string, string> = {}): Segment[] {
  const names = Object.keys(values)
  const marked = Object.fromEntries(names.map((name, index) => [name, `${MARK}${index}${MARK}`]))
  return t(key, { ...plain, ...marked })
    .split(MARK)
    .map((part, index) =>
      index % 2 === 1 ? { text: values[names[Number(part)] ?? ''] ?? '', code: true } : { text: part, code: false }
    )
    .filter((segment) => segment.text !== '')
}
