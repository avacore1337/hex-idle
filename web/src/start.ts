/** What `web/start.mjs` says, or `null` if that isn't for this branch. */
export const start: { branch: string; preset: string } | null = import.meta.env.START
