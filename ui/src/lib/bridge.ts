// Passerelle vers le cœur : le seul endroit où le desktop et le web diffèrent (docs/adr/0002-cible-web.md).
// L'interface n'appelle jamais Tauri ni le module WebAssembly directement.

import type { Entitlements, Reply, Request } from './types';

export interface CoreBridge {
  readonly target: 'desktop' | 'web';
  send(request: Request): Promise<Reply>;
}

// Offre gratuite du web. Valeurs provisoires : les limites de chaque palier restent à décider.
const FREE_WEB: Entitlements = { max_circuits: 5, watermark: true };

const WEB_STORE = 'unifil-web-document';

export async function createBridge(): Promise<CoreBridge> {
  if ('__TAURI_INTERNALS__' in window) {
    const { invoke } = await import('@tauri-apps/api/core');
    return {
      target: 'desktop',
      send: async (request) => JSON.parse(await invoke<string>('dispatch', { request: JSON.stringify(request) })) as Reply,
    };
  }

  const wasm = await import('./core-wasm/core.js');
  await wasm.default();
  const engine = new wasm.WasmEngine(JSON.stringify(FREE_WEB));
  const call = (request: Request) => JSON.parse(engine.dispatch(JSON.stringify(request))) as Reply;

  // Sur le web, le travail est gardé dans le navigateur ; l'export de fichier viendra avec le format `.unifil`.
  try {
    const saved = localStorage.getItem(WEB_STORE);
    if (saved) call({ op: 'load', document: JSON.parse(saved) });
  } catch {
    /* stockage indisponible ou document illisible : on repart d'un document neuf */
  }

  return {
    target: 'web',
    send: async (request) => {
      const reply = call(request);
      try {
        localStorage.setItem(WEB_STORE, JSON.stringify(reply.view.document));
      } catch {
        /* stockage indisponible */
      }
      return reply;
    },
  };
}
