const messages: Record<string, string> = {
  'actions.close': 'Close',
  'states.none': 'None',
}

/** English-only stand-in for V1Per's i18n plugin, so the copied primitives work unchanged. */
export const useI18n = () => ({ t: (key: string) => messages[key] ?? key })
