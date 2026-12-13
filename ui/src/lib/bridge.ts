// Passerelle vers le cœur : le seul endroit où le desktop et le web diffèrent (docs/adr/0002-cible-web.md).
// L'interface n'appelle jamais Tauri ni le module WebAssembly directement.
// Fichier `.unifil` : docs/adr/0003-fichier-unifil.md. Écran d'accueil : docs/adr/0005-accueil.md.

import { emptyProfile } from './types';
import { AUTHOR_SITE } from './about';
import type { Document, Profile, Reply, Request, StoredTemplate, TemplateInfo, TrikkerNote } from './types';

/** Le projet ouvert : la réponse du cœur et le nom de son fichier (`null` sur le web). */
export interface Project { reply: Reply; name: string | null }

/** Un projet récent de l'écran d'accueil (desktop). */
export interface Recent {
  path: string;
  /** Nom du fichier sans extension. */
  name: string;
  /** Dossier, avec `~` pour le dossier personnel. */
  folder: string;
  address: string;
  client: string;
  number: string;
  version: string;
  circuits: number;
  /** Points à corriger à la dernière sauvegarde : 0 = prêt pour le contrôle. */
  errors: number;
  pinned: boolean;
  /** Dernière modification du fichier, en secondes depuis 1970. */
  modified: number | null;
  exists: boolean;
  /** Miniature du schéma (SVG autonome, affiché comme une image). */
  thumbnail: string | null;
}

/** Un projet de la corbeille d'Unifil (docs/adr/0034-corbeille-des-projets.md). L'interface ne rend que son `id`. */
export interface Trashed {
  id: string;
  /** Nom du fichier sans extension (desktop) ; vide sur le web. */
  name: string;
  /** Dossier d'origine, avec `~` pour le dossier personnel (desktop) ; vide sur le web. */
  folder: string;
  address: string;
  client: string;
  /** Mis à la corbeille, en secondes depuis 1970. */
  deleted: number;
  thumbnail: string | null;
}

/** Ce que l'interface apprend au lancement. */
export interface Startup {
  /** Projet que le système a demandé d'ouvrir (double-clic sur un fichier). */
  opened: Project | null;
  /** Projet ouvert quand Unifil s'est arrêté sans se fermer normalement. */
  unclean: string | null;
  unclean_name: string | null;
  /** Desktop : nom du projet dont les dernières modifications n'ont pas pu être écrites et attendent dans la copie
   * de secours (docs/adr/0021-copie-de-secours.md). */
  recovery: string | null;
}

/** Projet ouvert depuis l'extérieur (glissé sur la fenêtre, ouvert par le système). */
export interface External { opened: Project | null; error: string | null }

/** Échec d'accès au fichier ; `code` se traduit par `error.<code>`. */
export class FileError extends Error {
  constructor(readonly code: string) { super(code); }
}

export interface CoreBridge {
  readonly target: 'desktop' | 'web';
  send(request: Request): Promise<Reply>;
  /** Au lancement, avant l'écran d'accueil. Desktop : aucun projet ouvert. Web : reprend le travail gardé par le navigateur. */
  init(date: string): Promise<Reply>;
  /** Juste après `init` : un projet demandé par le système, une fermeture anormale à signaler. */
  startup(): Promise<Startup>;
  /** Desktop : reprend le travail de la copie de secours, comme une étape annulable sur le fichier du projet.
   * L'interface écrit ensuite le projet dans son fichier (`save`). */
  resumeRecovery?(): Promise<Project>;
  /** Desktop : l'utilisateur ne reprend pas ce travail ; la copie de secours est effacée. */
  discardRecovery?(): Promise<void>;
  /** Web : appelé quand le navigateur cesse (`false`) ou recommence (`true`) de garder le projet. */
  onKept?(handler: (kept: boolean) => void): void;
  /** Retour à l'accueil : le projet est enregistré et refermé. Web : en quittant la démonstration, le projet du
   * navigateur est relu et renvoyé ici ; sinon `null`. */
  home(): Promise<Project | null | void>;
  /** Web : ouvre le projet de démonstration (docs/adr/0036-projet-de-demonstration.md). Il se modifie, mais rien
   * n'est écrit dans le navigateur tant qu'il est ouvert ; le projet du navigateur reste tel quel. */
  openDemo?(): Promise<Project>;
  /** Projets récents, épinglés d'abord. Web : aucun (un seul projet, celui du navigateur). */
  recent(): Promise<Recent[]>;
  openRecent?(path: string): Promise<Project>;
  forgetRecent?(path: string): Promise<void>;
  pinRecent?(path: string, pinned: boolean): Promise<void>;
  renameRecent?(path: string, stem: string): Promise<void>;
  /** Une copie à côté du projet : nouvelle version du dossier, ou même schéma pour un autre client. */
  duplicateRecent?(path: string, mode: 'version' | 'client', date: string, stem: string): Promise<Project>;
  revealRecent?(path: string): Promise<void>;
  /** Desktop : met le fichier d'un projet récent dans la corbeille d'Unifil ; renvoie son identifiant, pour « Annuler ». */
  trashRecent?(path: string): Promise<string>;
  /** Web : met le projet du navigateur dans la corbeille ; le navigateur repart d'un projet vide, renvoyé ici. */
  trashCurrent?(date: string): Promise<{ id: string; project: Project }>;
  /** La corbeille, les plus récemment supprimés d'abord ; ceux de plus de 30 jours sont effacés en la lisant. */
  trash(): Promise<Trashed[]>;
  /** Remet un projet de la corbeille. Desktop : dans son dossier, en tête de la liste ; renvoie `null`. Web : il
   * devient le projet du navigateur (seulement si celui-ci est vide ou téléchargé), renvoyé ici. */
  restoreTrash(id: string): Promise<Project | null>;
  /** Efface pour de bon un projet de la corbeille, ou toute la corbeille (`null`). */
  purgeTrash(id: string | null): Promise<void>;
  /** Un fichier déplacé : l'utilisateur montre où il est. `false` s'il annule. */
  locateRecent?(path: string): Promise<boolean>;
  /** Desktop : appelé à chaque projet ouvert depuis l'extérieur (glisser-déposer, double-clic). */
  onExternalOpen?(handler: (e: External) => void): Promise<void>;
  getProfile(): Promise<Profile>;
  setProfile(profile: Profile): Promise<void>;
  /** Les modèles de départ, avec leur miniature : les intégrés, puis les modèles personnels (les plus récents d'abord). */
  templates(): Promise<TemplateInfo[]>;
  /** Garde l'installation du projet ouvert comme modèle personnel, sans son cartouche (docs/adr/0007-modeles-personnels.md).
   * Renvoie la réponse du cœur : un refus (`empty_template`, `template_too_large`) n'écrit rien. */
  saveTemplate(name: string): Promise<Reply>;
  /** Renomme un modèle personnel ; le cœur réécrit son contenu. */
  renameTemplate(id: string, name: string): Promise<Reply>;
  /** Supprime un modèle personnel. Les projets commencés à partir de lui ne changent pas. */
  deleteTemplate(id: string): Promise<void>;
  /** Un projet, vide ou à partir d'un modèle (intégré : `template` ; personnel : son identifiant `personal`), avec
   * « Mes informations » dans le cartouche. Desktop : dans un nouveau fichier ; le projet en cours est déjà enregistré.
   * Web : remplace celui du navigateur. */
  newProject(date: string, stem: string, template?: string | null, personal?: string | null): Promise<Project>;
  /** Ouvre un fichier choisi par l'utilisateur ; `null` s'il annule. */
  open(): Promise<Project | null>;
  /** Un nouveau projet à partir d'un fichier Trikker choisi par l'utilisateur (docs/adr/0030-import-trikker.md) ;
   * `null` s'il annule. Desktop : dans un nouveau fichier, nommé comme le fichier Trikker ; le projet en cours est déjà
   * enregistré. Web : remplace celui du navigateur. Ce qui a été approché est dans `reply.report`. */
  openTrikker(date: string): Promise<Project | null>;
  /** Web : ouvre un fichier glissé sur la page. */
  openFile?(file: File): Promise<Project>;
  /** Desktop : écrit le projet dans son fichier (appelé peu après chaque changement). Web : rien à faire. */
  save(): Promise<Project>;
  /** Desktop : enregistre une copie ailleurs, qui devient le projet ouvert. Web : télécharge le fichier. `null` si annulé. */
  saveAs(stem: string): Promise<Project | null>;
  /** Produit le PDF du dossier. Desktop : l'enregistre où l'utilisateur choisit et renvoie le nom du fichier
   * (`null` s'il annule). Web : le télécharge et renvoie `null`. */
  exportPdf(stem: string): Promise<string | null>;
  /** Produit le fichier Trikker (`.trik`) du projet. Desktop : l'enregistre où l'utilisateur choisit ; `null` s'il annule.
   * Web : le télécharge (`name` vaut `null`). `report` : ce qui a été approché (docs/adr/0029-export-trikker.md). */
  exportTrikker(stem: string, date: string, lang: string): Promise<{ name: string | null; report: TrikkerNote[] } | null>;
  /** Web : miniature du schéma du projet du navigateur. */
  thumbnail(): Promise<string>;
  /** Taille de toute l'interface, de 1 à 1,5. */
  setZoom(scale: number): Promise<void>;
  /** Ouvre une source officielle du RGIE (`rules::SOURCE_SITES`) dans le navigateur. Desktop : refusée par Rust
   * si l'adresse n'est pas sur un site officiel. */
  openSource(url: string): Promise<void>;
  /** Ouvre le site de l'auteur (`AUTHOR_SITE`, about.ts) dans le navigateur. */
  openAuthorSite(): Promise<void>;
}

// Ancienne place du document du web, avant IndexedDB ; encore utilisée si IndexedDB est refusé
// (docs/adr/0021-copie-de-secours.md). Un document présent ici est toujours le plus récent : on n'y écrit que
// quand IndexedDB échoue, et on l'efface dès qu'IndexedDB l'a relu à l'identique.
const WEB_STORE = 'unifil-web-document';
const WEB_PROFILE = 'unifil-profile';
// Modèles personnels du web : `StoredTemplate[]`, les plus récents d'abord. Le cœur relit chacun avant de s'en servir.
const WEB_TEMPLATES = 'unifil-templates';
// Même limite que `file::MAX_FILE_BYTES` dans le cœur, vérifiée avant de lire le fichier en mémoire.
const MAX_FILE_BYTES = 40 * 1024 * 1024;
// Le travail du web est gardé dans IndexedDB, base `unifil-web` : le document (texte JSON, sous la clé `current`)
// et les images des fonds de plan, trop lourdes pour `localStorage` (environ 5 Mo), par clé
// (docs/adr/0018-fond-de-plan.md, docs/adr/0021-copie-de-secours.md).
const WEB_DB = 'unifil-web';
const PICTURE_STORE = 'pictures';
const DOCUMENT_STORE = 'document';
// Corbeille du web (docs/adr/0034-corbeille-des-projets.md) : par identifiant, le fichier `.unifil` complet (images
// comprises) et ce que la section « Corbeille » en montre.
const TRASH_STORE = 'trash';
const TRASH_DAYS = 30;
type WebTrashed = Trashed & { file: string };
const DOCUMENT_KEY = 'current';
let webDb: Promise<IDBDatabase> | null = null;
function store<T>(name: string, mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  webDb ??= new Promise((resolve, reject) => {
    // Version 1 : les images seules ; version 2 : le document aussi ; version 3 : la corbeille.
    const r = indexedDB.open(WEB_DB, 3);
    r.onupgradeneeded = () => {
      for (const s of [PICTURE_STORE, DOCUMENT_STORE, TRASH_STORE]) if (!r.result.objectStoreNames.contains(s)) r.result.createObjectStore(s);
    };
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
    r.onblocked = () => reject(new Error('blocked')); // un autre onglet garde l'ancienne version ouverte
  });
  return webDb.then((db) => new Promise<T>((resolve, reject) => {
    const tx = db.transaction(name, mode);
    const r = run(tx.objectStore(name));
    // Une écriture ne compte qu'une fois la transaction terminée (`oncomplete`), pas à la seule réponse de la requête.
    let result: T;
    r.onsuccess = () => { result = r.result; };
    tx.oncomplete = () => resolve(result);
    tx.onerror = () => reject(tx.error ?? r.error);
    tx.onabort = () => reject(tx.error ?? new Error('aborted'));
  }));
}
const pictures = <T>(mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>) => store(PICTURE_STORE, mode, run);
const readDocument = () => store<unknown>(DOCUMENT_STORE, 'readonly', (s) => s.get(DOCUMENT_KEY)).then((v) => (typeof v === 'string' ? v : null));
const writeDocument = (text: string) => store(DOCUMENT_STORE, 'readwrite', (s) => s.put(text, DOCUMENT_KEY));
/** Les clés des images que montre le document (fonds de plan, images posées et logo du cartouche). */
const shownPictures = (doc: Document) => [
  ...doc.floors.flatMap((f) => [...(f.background ? [f.background.picture] : []), ...(f.images ?? []).map((i) => i.picture)]),
  ...(doc.meta.logo ? [doc.meta.logo.picture] : []),
];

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
  const send = async (request: Request) => JSON.parse(await call<string>('dispatch', { request: JSON.stringify(request) })) as Reply;
  return {
    target: 'desktop',
    send,
    init: () => send({ op: 'get' }),
    startup: async () => {
      const s = await call<{ opened: Opened | null; unclean: string | null; unclean_name: string | null; recovery: string | null }>('startup');
      return { ...s, opened: s.opened && project(s.opened) };
    },
    resumeRecovery: async () => project(await call<Opened>('resume_recovery')),
    discardRecovery: () => call<void>('discard_recovery'),
    home: () => call<void>('home'),
    recent: () => call<Recent[]>('recent_projects'),
    openRecent: async (path) => project(await call<Opened>('open_recent', { path })),
    forgetRecent: (path) => call<void>('forget_recent', { path }),
    pinRecent: (path, pinned) => call<void>('pin_recent', { path, pinned }),
    renameRecent: (path, stem) => call<void>('rename_recent', { path, stem }),
    duplicateRecent: async (path, mode, date, stem) => project(await call<Opened>('duplicate_recent', { path, mode, date, stem })),
    revealRecent: (path) => call<void>('reveal_recent', { path }),
    trashRecent: (path) => call<string>('trash_recent', { path }),
    trash: () => call<Trashed[]>('list_trash'),
    restoreTrash: async (id) => { await call<void>('restore_trash', { id }); return null; },
    purgeTrash: (id) => call<void>('purge_trash', { id }),
    locateRecent: (path) => call<boolean>('locate_recent', { path }),
    onExternalOpen: async (handler) => {
      const { listen } = await import('@tauri-apps/api/event');
      await listen<{ opened: Opened | null; error: string | null }>('external-open', (e) =>
        handler({ opened: e.payload.opened && project(e.payload.opened), error: e.payload.error }));
    },
    getProfile: () => call<Profile>('get_profile'),
    setProfile: (profile) => call<void>('set_profile', { profile }),
    templates: async () => (JSON.parse(await call<string>('list_templates')) as Reply).templates ?? [],
    saveTemplate: async (name) => JSON.parse(await call<string>('save_template', { name })) as Reply,
    renameTemplate: async (id, name) => JSON.parse(await call<string>('rename_template', { id, name })) as Reply,
    deleteTemplate: (id) => call<void>('delete_template', { id }),
    newProject: async (date, stem, template = null, personal = null) => project(await call<Opened>('new_project', { date, stem, template, personal })),
    open: async () => {
      const o = await call<Opened | null>('open_project');
      return o && project(o);
    },
    openTrikker: async (date) => {
      const o = await call<Opened | null>('open_trikker', { date });
      return o && project(o);
    },
    save: async () => project(await call<Opened>('save_project')),
    saveAs: async (stem) => {
      const o = await call<Opened | null>('save_project_as', { stem });
      return o && project(o);
    },
    exportPdf: (stem) => call<string | null>('export_pdf', { stem }),
    exportTrikker: (stem, date, lang) => call<{ name: string | null; report: TrikkerNote[] } | null>('export_trikker', { stem, date, lang }),
    thumbnail: async () => (await send({ op: 'thumbnail' })).file ?? '',
    setZoom: (scale) => call<void>('set_zoom', { scale }),
    openSource: (url) => call<void>('open_source', { url }),
    openAuthorSite: () => call<void>('open_author_site'),
  };
}

async function web(): Promise<CoreBridge> {
  const wasm = await import('./core-wasm/core.js');
  await wasm.default();
  const engine = new wasm.WasmEngine();
  const call = (request: Request) => JSON.parse(engine.dispatch(JSON.stringify(request))) as Reply;

  // Sur le web, le travail est gardé dans le navigateur ; le fichier `.unifil` se télécharge et s'ouvre à la demande.
  // On ne réécrit le stockage qu'après une requête qui change le document : une lecture, les traductions ou le PDF
  // ne doivent jamais écraser le projet gardé (ils arrivent parfois avant sa reprise).
  const CHANGES: Request['op'][] = ['apply', 'apply_ai', 'undo', 'redo', 'new', 'import', 'open_trikker', 'background', 'image', 'logo'];

  // Le navigateur garde-t-il le projet ? Faux quand IndexedDB et `localStorage` ont tous deux refusé : l'interface
  // le dit tant que dure le problème (rien ne se perd en silence).
  let keptOk = true;
  let onKept: ((kept: boolean) => void) | null = null;
  const setKept = (ok: boolean) => {
    if (ok === keptOk) return;
    keptOk = ok;
    onKept?.(ok);
  };
  // Écritures du document, l'une après l'autre : seul le dernier état attend, une ancienne version ne passe jamais
  // après une plus récente, et un clic n'attend ni la sérialisation JSON ni l'écriture.
  let waiting: Document | null = null;
  let writer: Promise<void> | null = null;
  const keepDocument = (doc: Document) => {
    waiting = doc;
    writer ??= (async () => {
      await new Promise<void>((r) => setTimeout(r, 0));
      while (waiting !== null) {
        const next = waiting;
        waiting = null;
        setKept(await storeDocument(JSON.stringify(next)));
      }
      writer = null;
    })();
  };
  // Les images déjà gardées dans IndexedDB : une image ne s'y écrit qu'une fois.
  const kept = new Set<string>();
  const keepPictures = async (doc: Document) => {
    for (const key of shownPictures(doc)) {
      if (kept.has(key)) continue;
      const url = call({ op: 'picture', key }).file;
      if (!url) continue;
      await pictures('readwrite', (s) => s.put(url.slice(url.indexOf(',') + 1), key));
      kept.add(key);
    }
  };
  // Les images qu'aucun niveau du document ne montre quittent le navigateur (poste partagé, autre projet).
  // Si une annulation en ramène une, `keepPictures` la réécrit.
  const forgetPictures = async (doc: Document) => {
    const shown = new Set(shownPictures(doc));
    const keys = await pictures<IDBValidKey[]>('readonly', (s) => s.getAllKeys());
    for (const k of keys) {
      if (shown.has(String(k))) continue;
      await pictures('readwrite', (s) => s.delete(k));
      kept.delete(String(k));
    }
  };
  // Démonstration ouverte : le moteur tient l'exemple, et rien ne s'écrit (document, images, corbeille).
  let demo = false;
  const send = async (request: Request) => {
    const reply = call(request);
    if (demo) return reply;
    if (reply.ok && reply.view && (request.op === 'new' || request.op === 'import' || request.op === 'open_trikker')) {
      // Une image restée là n'est qu'une copie de trop : on ne bloque pas le projet pour elle.
      await forgetPictures(reply.view.document).catch(() => undefined);
    }
    if (reply.ok && reply.view && CHANGES.includes(request.op)) {
      keepDocument(reply.view.document);
      try {
        await keepPictures(reply.view.document);
      } catch {
        // Le fond est bien sous le niveau, mais ce navigateur ne le gardera pas : on le dit, plutôt que de le perdre
        // en silence au prochain rechargement. Le fichier téléchargé, lui, le contient.
        return { ...reply, ok: false, error: { code: 'picture_not_kept' } };
      }
    }
    return reply;
  };
  const importFile = async (file: File): Promise<Project> => {
    if (file.size > MAX_FILE_BYTES) throw new FileError('file_too_large');
    // Importé comme une étape annulable : le projet du navigateur reste à un « Annuler » près.
    return { reply: await send({ op: 'import', file: await file.text() }), name: null };
  };
  const storedTemplates = (): StoredTemplate[] => {
    try {
      const list: unknown = JSON.parse(localStorage.getItem(WEB_TEMPLATES) ?? '[]');
      if (!Array.isArray(list)) return [];
      // Une liste modifiée à la main : on garde chaque identifiant une fois, le contenu est relu par le cœur.
      const ids = new Set<string>();
      return list.filter((x): x is StoredTemplate => typeof x?.id === 'string' && typeof x?.file === 'string' && !ids.has(x.id) && !!ids.add(x.id));
    } catch {
      return [];
    }
  };
  const storeTemplates = (list: StoredTemplate[]) => {
    try {
      localStorage.setItem(WEB_TEMPLATES, JSON.stringify(list));
    } catch {
      throw new FileError('template_write_failed'); // stockage plein ou indisponible
    }
  };
  // Même forme que sur le desktop : l'heure en millisecondes, sur 16 chiffres.
  const newTemplateId = (list: StoredTemplate[]) => {
    const base = String(Date.now()).padStart(16, '0');
    let id = base;
    for (let n = 2; list.some((x) => x.id === id); n++) id = `${base}-${String(n).padStart(3, '0')}`;
    return id;
  };
  const getProfile = (): Profile => {
    try {
      return { ...emptyProfile(), ...JSON.parse(localStorage.getItem(WEB_PROFILE) ?? '{}') };
    } catch {
      return emptyProfile();
    }
  };

  const bridge: CoreBridge = {
    target: 'web',
    send,
    init: async (date) => {
      // Reprend un document gardé, avec les images de ses fonds ; une image perdue ne coûte que le fond de son
      // niveau (le cœur le retire). `null` si le document est illisible ou refusé par le cœur.
      const resume = async (saved: string) => {
        try {
          const document = JSON.parse(saved) as Document;
          const found: Record<string, string> = {};
          for (const key of shownPictures(document)) {
            const data = await pictures<string | undefined>('readonly', (s) => s.get(key)).catch(() => undefined);
            if (typeof data === 'string') { found[key] = data; kept.add(key); }
          }
          const loaded = call({ op: 'load', document, pictures: found });
          return loaded.ok ? loaded : null;
        } catch {
          return null;
        }
      };
      // Un document resté dans `localStorage` est le plus récent (IndexedDB refusé, ou ouvert avant IndexedDB) ;
      // s'il est refusé, celui d'IndexedDB.
      const old = readLocal();
      let loaded = old === null ? null : await resume(old);
      const fromLocal = loaded !== null;
      if (!loaded) {
        const stored = await readDocument().catch(() => null);
        if (stored !== null) loaded = await resume(stored);
      }
      // Plus d'annulation possible après un rechargement : les images qu'aucun niveau ne montre partent, même si le
      // document a été refusé. Une image restée là n'est qu'une copie de trop : on ne bloque pas le démarrage.
      await forgetPictures(loaded?.view ? loaded.view.document : ({ floors: [] } as unknown as Document)).catch(() => undefined);
      if (loaded) {
        // Passage dans IndexedDB : le texte tel qu'il était, effacé de `localStorage` seulement une fois relu à
        // l'identique. Sinon il y reste, et sera repris au prochain démarrage.
        if (fromLocal && (await moveToIndexedDb(old!))) removeLocal();
        return call({ op: 'get' });
      }
      // Rien de gardé, ou rien de lisible : un document neuf, qui n'est écrit qu'à la première modification.
      return call({ op: 'new', date, profile: getProfile() });
    },
    startup: async () => ({ opened: null, unclean: null, unclean_name: null, recovery: null }),
    onKept: (handler) => { onKept = handler; handler(keptOk); },
    home: async () => {
      if (!demo) return null;
      // Le moteur ne tient qu'un document : on relit celui du navigateur, comme au démarrage.
      demo = false;
      return { reply: await bridge.init(new Date().toISOString().slice(0, 10)), name: null };
    },
    openDemo: async () => {
      // Ce qui attend d'être écrit l'est d'abord : le projet du navigateur est à jour avant que le moteur change.
      await writer;
      const file = (await import('./demo/demo.unifil?raw')).default;
      demo = true;
      const reply = call({ op: 'open', file });
      if (!reply.ok) demo = false;
      return { reply, name: null };
    },
    recent: async () => [],
    trashCurrent: async (date) => {
      // Le fichier complet, tel qu'un téléchargement : le cœur le relira pour le restaurer.
      const file = call({ op: 'save' }).file;
      if (file === undefined) throw new FileError('trash_failed');
      const current = call({ op: 'get' });
      const kept = await trashed();
      let n = Date.now();
      while (kept.some((x) => x.id === String(n).padStart(16, '0'))) n++;
      const entry: WebTrashed = {
        id: String(n).padStart(16, '0'), name: '', folder: '', address: current.view?.address ?? '', client: current.view?.document.meta.client ?? '',
        deleted: Math.floor(Date.now() / 1000), thumbnail: call({ op: 'thumbnail' }).file ?? null, file,
      };
      try {
        await store(TRASH_STORE, 'readwrite', (s) => s.put(entry, entry.id));
      } catch {
        throw new FileError('trash_failed'); // rien n'est effacé tant que la corbeille ne l'a pas
      }
      // Le navigateur ne garde plus rien : au prochain démarrage, il repart de l'écran de bienvenue. Les images du
      // projet sont dans son fichier, à la corbeille ; celles qui restent à côté partent au prochain démarrage.
      waiting = null; // une écriture en attente ne remet pas le projet supprimé
      await writer;
      await store(DOCUMENT_STORE, 'readwrite', (s) => s.delete(DOCUMENT_KEY)).catch(() => undefined);
      removeLocal();
      return { id: entry.id, project: { reply: call({ op: 'new', date, profile: getProfile() }), name: null } };
    },
    trash: async () => (await trashed()).map(({ file: _file, ...shown }) => shown),
    restoreTrash: async (id) => {
      const entry = (await trashed()).find((x) => x.id === id);
      if (!entry) throw new FileError('trash_failed');
      // Relu par le cœur comme tout fichier ; il ne quitte la corbeille qu'une fois accepté.
      const reply = await send({ op: 'import', file: entry.file });
      if (reply.ok) await store(TRASH_STORE, 'readwrite', (s) => s.delete(id));
      return { reply, name: null };
    },
    purgeTrash: async (id) => {
      await store(TRASH_STORE, 'readwrite', (s) => (id === null ? s.clear() : s.delete(id)));
    },
    getProfile: async () => getProfile(),
    setProfile: async (profile) => {
      try {
        localStorage.setItem(WEB_PROFILE, JSON.stringify(profile));
      } catch {
        throw new FileError('file_write_failed');
      }
    },
    templates: async () => call({ op: 'templates', personal: storedTemplates() }).templates ?? [],
    saveTemplate: async (name) => {
      const list = storedTemplates();
      const reply = call({ op: 'save_template', name });
      if (reply.ok && reply.file !== undefined) storeTemplates([{ id: newTemplateId(list), file: reply.file }, ...list]);
      return reply;
    },
    renameTemplate: async (id, name) => {
      const list = storedTemplates();
      const stored = list.find((x) => x.id === id);
      if (!stored) throw new FileError('template_read_failed');
      const reply = call({ op: 'rename_template', file: stored.file, name });
      if (reply.ok && reply.file !== undefined) storeTemplates(list.map((x) => (x.id === id ? { id, file: reply.file! } : x)));
      return reply;
    },
    deleteTemplate: async (id) => storeTemplates(storedTemplates().filter((x) => x.id !== id)),
    // Un nouveau projet remplace celui du navigateur : l'écran d'accueil ne le propose que s'il est dans un fichier ou vide.
    newProject: async (date, _stem, template = null, personal = null) => {
      const file = personal === null ? null : storedTemplates().find((x) => x.id === personal)?.file;
      if (file === undefined) throw new FileError('template_read_failed');
      return { reply: await send({ op: 'new', date, template, template_file: file, profile: getProfile() }), name: null };
    },
    open: async () => {
      const file = await pickFile();
      return file ? importFile(file) : null;
    },
    openFile: importFile,
    openTrikker: async (date) => {
      const file = await pickFile('.trik');
      if (!file) return null;
      if (file.size > MAX_FILE_BYTES) throw new FileError('file_too_large');
      return { reply: await send({ op: 'open_trikker', file: await file.text(), date }), name: null };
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
    exportTrikker: async (stem, date, lang) => {
      const reply = call({ op: 'trikker', date, lang });
      if (reply.file === undefined) throw new FileError('file_write_failed');
      download(reply.file, stem + '.trik', 'application/octet-stream');
      return { name: null, report: reply.report ?? [] };
    },
    thumbnail: async () => call({ op: 'thumbnail' }).file ?? '',
    // Le zoom CSS agrandit toute la page ; les navigateurs actuels le reportent sur les coordonnées des clics.
    // Le zoom CSS agrandit aussi `100vh` : `--text-zoom` permet à la fenêtre de l'application de garder la hauteur de
    // l'écran (`#app`, App.svelte). Sinon, à 150 %, le bas de l'écran (barre d'état, pied de la fiche) sortait de la fenêtre.
    setZoom: async (scale) => { const z = String(Math.min(1.5, Math.max(1, scale))); document.documentElement.style.zoom = z; document.documentElement.style.setProperty('--text-zoom', z); },
    // Nouvel onglet, sans accès à cette page (`noopener`) ni adresse d'origine transmise (`noreferrer`).
    openSource: async (url) => { window.open(url, '_blank', 'noopener,noreferrer'); },
    openAuthorSite: async () => { window.open(AUTHOR_SITE, '_blank', 'noopener,noreferrer'); },
  };
  return bridge;
}

/** La corbeille du web, les plus récents d'abord ; ce qui a plus de 30 jours, ou ne se lit pas, part pour de bon. */
async function trashed(): Promise<WebTrashed[]> {
  const all = await store<unknown[]>(TRASH_STORE, 'readonly', (s) => s.getAll()).catch(() => [] as unknown[]);
  const limit = Date.now() / 1000 - TRASH_DAYS * 86_400;
  const ok = (x: unknown): x is WebTrashed => {
    const e = x as WebTrashed;
    return typeof e?.id === 'string' && typeof e.file === 'string' && typeof e.deleted === 'number';
  };
  const keep = all.filter((x): x is WebTrashed => ok(x) && x.deleted > limit);
  for (const x of all) {
    if (ok(x) && x.deleted <= limit) await store(TRASH_STORE, 'readwrite', (s) => s.delete(x.id)).catch(() => undefined);
  }
  return keep.sort((a, b) => b.deleted - a.deleted || b.id.localeCompare(a.id));
}

function readLocal(): string | null {
  try {
    return localStorage.getItem(WEB_STORE);
  } catch {
    return null;
  }
}

function removeLocal() {
  try {
    localStorage.removeItem(WEB_STORE);
  } catch {
    /* stockage indisponible : le document y reste, il sera repris au prochain démarrage */
  }
}

/** Écrit le document dans IndexedDB et le relit : vrai s'il y est à l'identique. */
async function moveToIndexedDb(text: string): Promise<boolean> {
  try {
    await writeDocument(text);
    return (await readDocument()) === text;
  } catch {
    return false;
  }
}

/** Garde le document : dans IndexedDB, sinon dans `localStorage`. Faux si aucun des deux n'en veut. */
async function storeDocument(text: string): Promise<boolean> {
  try {
    await writeDocument(text);
    // Une copie de `localStorage` serait plus ancienne, et reprise à sa place au prochain démarrage.
    removeLocal();
    return true;
  } catch {
    try {
      localStorage.setItem(WEB_STORE, text);
      return true;
    } catch {
      return false;
    }
  }
}

function pickFile(accept = '.unifil'): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = accept;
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
