import { createApp } from "vue"
import init, { wiki } from "../../pkg/hex_wasm.js"
import WikiPage from "./WikiPage.vue"
import "./wiki.css"

// Only the numbers, without starting a game: that would take over from the tab
// that the player has open.
await init()
createApp(WikiPage, { now: JSON.parse(wiki()) }).mount("#wiki")
