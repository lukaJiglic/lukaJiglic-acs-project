// First: the router reads the address when it is loaded.
import './lib/language-start'
import { createPinia } from 'pinia'
import { createApp } from 'vue'
import App from './App.vue'
import { startEngine } from './engine/connect'
import { startServiceWorker } from './lib/sw'
import { useGameStore } from './stores/game'
import { t } from './i18n'
import './styles/tokens.css'
import './styles/fonts.css'
import './styles/base.css'

const app = createApp(App).use(createPinia())
const game = useGameStore()
game.connect(startEngine())
document.title = t('app.name')
game.hello().catch((err: unknown) => console.error(err))
// The network loads in the worker; nothing waits for it (D64; spec 022).
// The service worker follows: it precaches the same weights, and two downloads
// at once can fail in Chromium's cache. loadModel never rejects.
void game.loadModel().then(startServiceWorker)
void game.init()
app.mount('#app')
