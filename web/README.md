# Web

The game in the browser, with a dev menu that can be hidden.

```text
nvm use
cd web
npm install     # the first time
npm run dev     # builds the WASM, then open http://localhost:5173
npm test        # plays through it in a real browser
```

After changing Rust code or files in `data/`, run `npm run wasm` in another terminal. The page reloads by itself, and your game is kept.
