// The options of the service worker registration (criterion 59), apart
// from sw.ts so a test can read them without the virtual module.
// onNeedReload does nothing: the plugin's default would reload the page
// when a new worker takes control, which must never happen during a deal.
export const SW_OPTIONS = {
  immediate: true,
  onNeedReload: (): void => {},
}
