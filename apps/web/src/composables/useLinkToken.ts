/**
 * The token of an invite or recovery link, from the URL fragment (`/invite#<token>`). The
 * fragment never reaches the server or its logs: the token travels only in request bodies.
 */
export function useLinkToken() {
  const route = useRoute()
  return computed(() => decodeURIComponent(route.hash.replace(/^#/, '')))
}
