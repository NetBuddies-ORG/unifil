import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import pkg from './package.json' with { type: 'json' };

// Politique de sécurité de contenu du site construit, pour le web et pour l'application empaquetée : la page ne
// charge que ses propres fichiers et ne joint aucun serveur (docs/adr/0006-sans-reseau.md). Absente en développement
// (rechargement à chaud de Vite). `wasm-unsafe-eval` : le cœur en WebAssembly de la version web. `data:` : les
// miniatures de schéma. `ipc:` : le dialogue avec le cœur Rust dans l'application desktop.
const CSP = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ipc: http://ipc.localhost; object-src 'none'; base-uri 'self'; form-action 'none'; frame-src 'none'";
const csp = {
  name: 'unifil-csp',
  apply: 'build' as const,
  transformIndexHtml: () => [{ tag: 'meta', attrs: { 'http-equiv': 'Content-Security-Policy', content: CSP }, injectTo: 'head-prepend' as const }],
};

// Le même site sert les deux cibles : chargé par Tauri (desktop) ou par un navigateur (web).
export default defineConfig({
  plugins: [svelte(), csp],
  // Numéro de version affiché à l'accueil et dans les réglages.
  define: { __APP_VERSION__: JSON.stringify(pkg.version) },
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: 'es2022' },
});
