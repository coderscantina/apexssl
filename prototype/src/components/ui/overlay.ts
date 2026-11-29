/**
 * The one scrim. Every modal surface (dialog, alert dialog, sheet) dims the
 * page with the same tone, so opening one from another does not step the
 * background through two different greys. `bg-overlay` is the scrim rung from
 * `app.css`. No blur: a light dim is enough to set a dialog apart, and the page
 * behind it stays readable.
 */
export const overlayClass =
  'fixed inset-0 z-50 bg-overlay data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0'
