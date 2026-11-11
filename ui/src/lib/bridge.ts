// Passerelle vers le cœur : le seul endroit où le desktop et le web diffèrent (docs/adr/0002-cible-web.md).
// L'interface n'appelle jamais Tauri ni le module WebAssembly directement.
// Fichier `.unifil` : docs/adr/0003-fichier-unifil.md.

import type { Entitlements, Reply, Request } from './types';

/** Le projet ouvert : la réponse du cœur et le nom de son fichier (`null` sur le web). */
export interface Project { reply: Reply; name: string | null }

/** Échec d'accès au fichier ; `code` se traduit par `error.<code>`. */
export class FileError extends Error {
  constructor(readonly code: string) { super(code); }
}

export interface CoreBridge {
  readonly target: 'desktop' | 'web';
  send(request: Request): Promise<Reply>;
  /** Au lancement. Desktop : rouvre le dernier projet, sinon en commence un. Web : reprend le travail gardé par le navigateur. */
  start(date: string, stem: string): Promise<Project>;
  /** Desktop seulement : un projet vide dans un nouveau fichier. Le projet en cours est déjà enregistré. */
  newProject?(date: string, stem: string): Promise<Project>;
  /** Ouvre un fichier choisi par l'utilisateur ; `null` s'il annule. */
  open(): Promise<Project | null>;
  /** Desktop : écrit le projet dans son fichier (appelé peu après chaque changement). Web : rien à faire. */
  save(): Promise<Project>;
  /** Desktop : enregistre une copie ailleurs, qui devient le projet ouvert. Web : télécharge le fichier. `null` si annulé. */
  saveAs(stem: string): Promise<Project | null>;
  /** Produit le PDF du dossier. Desktop : l'enregistre où l'utilisateur choisit et renvoie le nom du fichier
   * (`null` s'il annule). Web : le télécharge et renvoie `null`. */
  exportPdf(stem: string): Promise<string | null>;
}

// Offre gratuite du web. Valeurs provisoires : les limites de chaque palier restent à décider.
const FREE_WEB: Entitlements = { max_circuits: 5, watermark: true };

const WEB_STORE = 'unifil-web-document';
// Même limite que `file::MAX_FILE_BYTES` dans le cœur, vérifiée avant de lire le fichier en mémoire.
const MAX_FILE_BYTES = 10 * 1024 * 1024;

export async function createBridge(): Promise<CoreBridge> {
  if ('__TAURI_INTERNALS__' in window) return desktop();
  return web();
}

async function desktop(): Promise<CoreBridge> {
  const { invoke } = await import('@tauri-apps/api/core');
  type Opened = { reply: string; name: string | null };
  const project = (o: Opened): Project => ({ reply: JSON.parse(o.reply) as Reply, name: o.name });
  // Les commandes de fichier refusent avec un code (`file_write_failed`…) que l'interface traduit.
  async function call<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
    try {
      return await invoke<T>(command, args);
    } catch (e) {
      throw new FileError(typeof e === 'string' ? e : 'generic');
    }
  }
  return {
    target: 'desktop',
    send: async (request) => JSON.parse(await call<string>('dispatch', { request: JSON.stringify(request) })) as Reply,
    start: async (date, stem) => project(await call<Opened>('start', { date, stem })),
    newProject: async (date, stem) => project(await call<Opened>('new_project', { date, stem })),
    open: async () => {
      const o = await call<Opened | null>('open_project');
      return o && project(o);
    },
    save: async () => project(await call<Opened>('save_project')),
    saveAs: async (stem) => {
      const o = await call<Opened | null>('save_project_as', { stem });
      return o && project(o);
    },
    exportPdf: (stem) => call<string | null>('export_pdf', { stem }),
  };
}

async function web(): Promise<CoreBridge> {
  const wasm = await import('./core-wasm/core.js');
  await wasm.default();
  const engine = new wasm.WasmEngine(JSON.stringify(FREE_WEB));
  const call = (request: Request) => JSON.parse(engine.dispatch(JSON.stringify(request))) as Reply;

  // Sur le web, le travail est gardé dans le navigateur ; le fichier `.unifil` se télécharge et s'ouvre à la demande.
  const send = async (request: Request) => {
    const reply = call(request);
    try {
      localStorage.setItem(WEB_STORE, JSON.stringify(reply.view.document));
    } catch {
      /* stockage indisponible */
    }
    return reply;
  };

  return {
    target: 'web',
    send,
    start: async () => {
      try {
        const saved = localStorage.getItem(WEB_STORE);
        // Un document refusé par le cœur laisse le document neuf en place.
        if (saved) call({ op: 'load', document: JSON.parse(saved) });
      } catch {
        /* stockage indisponible ou document illisible : on repart d'un document neuf */
      }
      return { reply: call({ op: 'get' }), name: null };
    },
    open: async () => {
      const file = await pickFile();
      if (!file) return null;
      if (file.size > MAX_FILE_BYTES) throw new FileError('file_too_large');
      // Importé comme une étape annulable : le projet du navigateur reste à un « Annuler » près.
      return { reply: await send({ op: 'import', file: await file.text() }), name: null };
    },
    save: async () => ({ reply: call({ op: 'get' }), name: null }),
    saveAs: async (stem) => {
      const text = call({ op: 'save' }).file;
      if (text === undefined) throw new FileError('file_write_failed');
      download(text, stem + '.unifil', 'application/octet-stream');
      return { reply: await send({ op: 'saved' }), name: null };
    },
    exportPdf: async (stem) => {
      const pdf = call({ op: 'pdf' }).file;
      if (pdf === undefined) throw new FileError('pdf_write_failed');
      download(pdf, stem + '.pdf', 'application/pdf');
      return null;
    },
  };
}

function pickFile(): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.unifil';
    input.onchange = () => resolve(input.files?.[0] ?? null);
    input.oncancel = () => resolve(null);
    input.click();
  });
}

function download(text: string, name: string, type: string) {
  // Projet en `octet-stream` : sinon certains navigateurs renomment le fichier en `.json`.
  const url = URL.createObjectURL(new Blob([text], { type }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 0);
}
