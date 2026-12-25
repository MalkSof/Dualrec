import { createApp } from "vue";
import App from "./App.vue";
import Bar from "./Bar.vue";
import Bubble from "./Bubble.vue";
import "./styles.css";

// La misma página sirve a las tres ventanas: la principal, la burbuja y la barra.
const floating = { "#bubble": Bubble, "#bar": Bar }[location.hash];
if (floating) document.documentElement.classList.add("floating");
createApp(floating ?? App).mount("#app");
