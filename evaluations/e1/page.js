// Runs in the browser. measure.mjs calls these one by one.
import init, { Game } from "/pkg/hex_wasm.js"

await init()
const text = async (path) => (await fetch(path)).text()
const full = await text("/data/full.json")

const median = (values) => values.sort((a, b) => a - b)[Math.floor(values.length / 2)]

/** Milliseconds per call. The clock is coarse, so each sample is a batch. */
function perCall(calls, run, prepare = () => {}) {
  const samples = []
  for (let sample = 0; sample < 15; sample++) {
    prepare()
    const start = performance.now()
    for (let call = 0; call < calls; call++) run(call)
    samples.push((performance.now() - start) / calls)
  }
  return median(samples)
}

window.e1 = {
  stepping() {
    const time = (days) => {
      const samples = []
      for (let sample = 0; sample < 5; sample++) {
        const game = Game.load(full)
        const start = performance.now()
        game.advance(days * 24 * 60 * 60 * 10)
        samples.push(performance.now() - start)
        game.free()
      }
      return median(samples)
    }
    return { "1 day": time(1), "2 days": time(2) }
  },

  boundary() {
    const game = Game.load(full)
    const view = JSON.parse(game.view())
    const tiles = Object.entries(view.tiles)
    const [tile] = tiles.find(([, t]) => t.building?.building === "warehouse")
    const destroy = JSON.stringify({ type: "destroy", tile })
    const build = JSON.stringify({ type: "build", tile, building: "warehouse" })
    // Earns enough for the next batch.
    const earn = () => game.advance(24 * 60 * 60 * 10)
    const must = (result) => {
      const parsed = JSON.parse(result)
      if (!parsed.Ok) throw new Error(result)
    }
    return {
      "tiles in view": tiles.length,
      "dispatch + parse": perCall(200, (call) => must(game.dispatch(call % 2 ? build : destroy)), earn),
      "refused dispatch + parse": perCall(200, () => JSON.parse(game.dispatch(build))),
      "advance 1 tick + parse": perCall(200, () => JSON.parse(game.advance(1))),
      "whole view + parse": perCall(200, () => JSON.parse(game.view())),
      "load a save": perCall(20, () => Game.load(full).free()),
    }
  },

  async determinism() {
    const replays = (await text("/data/replays.jsonl")).trim().split("\n")
    const start = performance.now()
    let different = 0
    for (const replay of replays) {
      const game = Game.playReplay(replay)
      if (game.stateHash() !== JSON.parse(replay).state_hash) different++
      game.free()
    }
    return { replays: replays.length, different, seconds: (performance.now() - start) / 1000 }
  },
}
