import { icons as lucideIcons } from '@iconify-json/lucide'
import { addCollection } from '@iconify/vue'
import { createApp } from 'vue'

import App from '@/App.vue'
import { i18n } from '@/plugins/i18n'
import { installVueQuery } from '@/plugins/vue-query'
import { router } from '@/router'

import '@/assets/css/app.css'

// The bundled set renders icons locally, with no request to the Iconify API.
addCollection(lucideIcons)

const app = createApp(App)
app.use(i18n)
installVueQuery(app)
app.use(router)
app.mount('#app')
