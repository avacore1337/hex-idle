import { createApp } from "vue"
import init from "../pkg/hex_wasm.js"
import "./style.css"

await init()
// Imported after the WASM is ready, because it starts a game right away.
const { default: App } = await import("./App.vue")
createApp(App).mount("#app")
