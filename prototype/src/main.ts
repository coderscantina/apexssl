import { createApp } from 'vue'

import '@fontsource-variable/outfit'
import '@fontsource-variable/bricolage-grotesque/standard.css'

import App from './App.vue'
import './assets/css/app.css'
import { router } from './router'

createApp(App).use(router).mount('#app')
