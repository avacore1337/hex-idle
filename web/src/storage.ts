// What the browser remembers. Use this and never `localStorage` itself: the
// published game and the previews of all branches are on one address, so they
// share it. A preview, at `.../preview/<branch>/`, puts its folder before every
// key. The published game, its version with the dev menu at `.../dev/` and
// localhost use the keys as they are.
const preview = location.pathname.match(/\/(preview\/.+)\//)
const prefix = preview ? `${preview[1]}:` : ""

export const storage = {
  getItem: (key: string) => localStorage.getItem(prefix + key),
  setItem: (key: string, value: string) => localStorage.setItem(prefix + key, value),
  removeItem: (key: string) => localStorage.removeItem(prefix + key),
  /** Calls back when another tab of the same game sets this. */
  onSetElsewhere(key: string, callback: () => void) {
    addEventListener("storage", (event) => {
      if (event.key === prefix + key && event.newValue) callback()
    })
  },
}
