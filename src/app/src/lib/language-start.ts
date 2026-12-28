// Runs when it is imported, before the router (main.ts, spec 053): a
// `jezik=en` in the address becomes the setting and leaves the address, also
// when such a link is opened in the running app.
import { followLanguage, takeLanguage } from './language'

window.addEventListener('hashchange', takeLanguage)
takeLanguage()
followLanguage()
