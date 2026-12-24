import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defineConfig, type ViteDevServer } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import pkg from './package.json' with { type: 'json' };
import { NPM } from '../tools/notices/shipped.mjs';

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

// Décodeurs d'images JBIG2 et JPEG 2000 de pdf.js, en JavaScript, servis sous `pdfjs/` à leur nom d'origine (pdf.js
// les demande par `wasmUrl` + nom). Chargés par le worker seulement pour une page de PDF qui en contient
// (docs/adr/0018-fond-de-plan.md). La version WebAssembly n'est pas livrée : la politique du desktop la refuserait.
const PDFJS_DECODERS = ['jbig2_nowasm_fallback.js', 'openjpeg_nowasm_fallback.js'];
const pdfjsDir = fileURLToPath(new URL('./node_modules/pdfjs-dist/wasm/', import.meta.url));
const pdfjsDecoders = {
  name: 'unifil-pdfjs-decoders',
  configureServer(server: ViteDevServer) {
    server.middlewares.use('/pdfjs/', (req, res, next) => {
      const name = (req.url ?? '').replace(/^\//, '').split('?')[0];
      if (!PDFJS_DECODERS.includes(name)) return next();
      res.setHeader('content-type', 'text/javascript; charset=utf-8');
      res.end(readFileSync(pdfjsDir + name));
    });
  },
  generateBundle(this: { emitFile: (f: { type: 'asset'; fileName: string; source: Uint8Array }) => string }) {
    for (const name of PDFJS_DECODERS) this.emitFile({ type: 'asset', fileName: `pdfjs/${name}`, source: readFileSync(pdfjsDir + name) });
  },
};

// Licences des logiciels tiers (tools/notices/notices.mjs) : le fichier part tel quel avec les deux cibles, et la
// construction s'arrête si un paquet npm livré n'y figure pas.
const notices = {
  name: 'unifil-notices',
  apply: 'build' as const,
  generateBundle(this: { emitFile: (f: { type: 'asset'; fileName: string; source: Uint8Array }) => string }, _: unknown, bundle: Record<string, { type: string; moduleIds?: string[] }>) {
    for (const chunk of Object.values(bundle)) for (const id of chunk.moduleIds ?? []) {
      const name = id.split('node_modules/').length > 1 ? id.split('node_modules/').pop()!.match(/^(@[^/]+\/)?[^/]+/)![0] : null;
      if (name && !NPM.includes(name)) throw new Error(`${name} est livré sans sa licence : l'ajouter à tools/notices/shipped.mjs, puis lancer « pnpm notices ».`);
    }
    this.emitFile({ type: 'asset', fileName: 'licences.txt', source: readFileSync(fileURLToPath(new URL('./src/lib/notices.gen.txt', import.meta.url))) });
  },
};

// Le même site sert les deux cibles : chargé par Tauri (desktop) ou par un navigateur (web).
export default defineConfig({
  plugins: [svelte(), csp, pdfjsDecoders, notices],
  // Numéro de version affiché à l'accueil et dans les réglages.
  define: { __APP_VERSION__: JSON.stringify(pkg.version) },
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: 'es2022' },
});
