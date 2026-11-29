/**
 * Design review round 4 only: `?v=b` shows the second variant of the Stats page, project picker,
 * search, instance activity and move sheet. Deleted together with the variants that lose.
 */
export function useReviewVariant() {
  const route = useRoute()
  return computed<'a' | 'b'>(() => (route.query.v === 'b' ? 'b' : 'a'))
}
