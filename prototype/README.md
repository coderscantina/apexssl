# ApexSSL UX prototype

Throwaway prototype for the milestone 04 design review: switchable design variants of the main ApexSSL screens (`/v/<surface>/<a|b|c>`) on mock data, built with the tokens and UI primitives of V1Per and Holocron. It has no backend and is not the product's frontend. Run `bun install && bun run dev`, open http://localhost:5191, and set the theme with `localStorage.setItem('theme', 'light' | 'dark')`.


Some files here were copied from v1per, which is AGPL-3.0. That is fine for a local design reference, but nothing from `prototype/` may move into `apps/web`: take the same primitives from holocron (MIT) instead. The folder is deleted when milestone 04 closes, before any release.
