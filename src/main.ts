import {createApp} from "vue";
import "vue-virtual-scroller/dist/vue-virtual-scroller.css";
import "@/assets/font/font.css"

import App from "./App.vue";

import './assets/css/main.css'
import router from './router';

const app = createApp(App)
app.use(router)
app.mount("#app");
