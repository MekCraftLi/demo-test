import {createApp} from "vue";
import "vue-virtual-scroller/dist/vue-virtual-scroller.css";
import "@/assets/font/font.css"

import App from "./App.vue";

import './assets/css/main.css'
import router from './router';
import {createPinia}  from "pinia";

const app = createApp(App)
const pinia = createPinia();

app.use(router)
app.use(pinia)
app.mount("#app");

window.__APP__ = {app, router}
