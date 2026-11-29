/** Times from the API are Unix milliseconds. Shown in the browser's own locale and zone. */

const relative = new Intl.RelativeTimeFormat('en', { numeric: 'auto' })
const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' })
const dayFormat = new Intl.DateTimeFormat('en', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })
const timeFormat = new Intl.DateTimeFormat('en', { timeStyle: 'short' })

const units: [Intl.RelativeTimeFormatUnit, number][] = [
  ['year', 365 * 24 * 3600_000],
  ['month', 30 * 24 * 3600_000],
  ['week', 7 * 24 * 3600_000],
  ['day', 24 * 3600_000],
  ['hour', 3600_000],
  ['minute', 60_000],
]

/** "3 days ago", "in 6 days", "now". */
export function fromNow(at: number, now = Date.now()): string {
  const delta = at - now
  const unit = units.find(([, size]) => Math.abs(delta) >= size)
  if (!unit) return relative.format(0, 'second')
  return relative.format(Math.round(delta / unit[1]), unit[0])
}

/** "Nov 29, 2026, 2:15 PM", for tooltips behind a relative time. */
export const formatDateTime = (at: number): string => dateTime.format(at)

/** "Sunday, November 29, 2026", for day-group rows. */
export const formatDay = (at: number): string => dayFormat.format(at)

/** "2:15 PM" */
export const formatTime = (at: number): string => timeFormat.format(at)

/** The local calendar day of a time, to group lists by. */
export const dayKey = (at: number): string => new Date(at).toDateString()

const utcDayFormat = new Intl.DateTimeFormat('en', { month: 'short', day: 'numeric', timeZone: 'UTC' })
const utcWeekdayFormat = new Intl.DateTimeFormat('en', { weekday: 'short', month: 'short', day: 'numeric', timeZone: 'UTC' })
const DAY_MS = 86_400_000

/** "Nov 24", for a `YYYY-MM-DD` day of the stats API, which counts days in UTC. */
export const formatStatsDay = (day: string): string => utcDayFormat.format(Date.parse(day))

/** "Tue, Nov 24" */
export const formatStatsWeekday = (day: string): string => utcWeekdayFormat.format(Date.parse(day))

/** The last `days` days in UTC up to today, both ends included, as the stats API takes them. */
export function lastDays(days: number, now = Date.now()): { from: string; to: string } {
  const day = (at: number) => new Date(at).toISOString().slice(0, 10)
  return { from: day(now - (days - 1) * DAY_MS), to: day(now) }
}
