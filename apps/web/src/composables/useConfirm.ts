/**
 * What a confirm dialog is about. The target outlives the closing animation, so the dialog's
 * text doesn't blank out while it fades.
 */
export function useConfirm<T>() {
  const target = shallowRef<T | null>(null)
  const open = ref(false)
  return {
    target,
    open,
    ask(value: T) {
      target.value = value
      open.value = true
    },
  }
}
