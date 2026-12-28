// Passerelle vers le cœur : le seul endroit où le desktop et le web diffèrent (docs/adr/0002-cible-web.md).
// L'interface n'appelle jamais Tauri ni le module WebAssembly directement.
// Fichier `.unifil` : docs/adr/0003-fichier-unifil.md. Écran d'accueil : docs/adr/0005-accueil.md.

import { emptyProfile } from './types';
import { AUTHOR_SITE } from './about';
import type { Document, Lesson, Preview, Profile, Reply, Request, StoredTemplate, TemplateContent, TemplateInfo, TrikkerNote, View } from './types';

/** Le projet ouvert : la réponse du cœur et le nom de son fichier (`null` sur le web). */
export interface Project { reply: Reply; name: string | null }

/** Un projet de l'écran d'accueil. Desktop : un projet récent, par son chemin. Web : un projet gardé par le navigateur,
 * par son identifiant (`path`), sans nom de fichier ni dossier (docs/adr/0046-plusieurs-projets-sur-le-web.md). */
export interface Recent {
  path: string;
  /** Nom du fichier sans extension ; vide sur le web. */
  name: string;
  /** Dossier, avec `~` pour le dossier personnel ; vide sur le web. */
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
  /** Web : téléchargé depuis sa dernière modification. */
  downloaded?: boolean;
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
  /** Retour à l'accueil : le projet est enregistré et refermé. Web : en quittant la démonstration, le dernier projet
   * ouvert est relu et renvoyé ici ; sinon `null`. */
  home(): Promise<Project | null | void>;
  /** Web : ouvre le projet de démonstration (docs/adr/0036-projet-de-demonstration.md). Il se modifie, mais rien
   * n'est écrit dans le navigateur tant qu'il est ouvert ; le projet du navigateur reste tel quel. */
  openDemo?(): Promise<Project>;
  /** Les dessins de l'exemple et les arrêts de sa visite, pour la planche de l'accueil
   * (docs/adr/0047-visite-de-l-exemple.md) : ce que « Ouvrir l'exemple » ouvre. Web : la démonstration, dessinée par
   * un second moteur aussitôt libéré. Desktop : le modèle `example`. Le document ouvert ne change pas. `null` si le
   * cœur ne répond pas. */
  examplePreview(): Promise<Preview | null>;
  /** Les feuilles du projet d'exemple montrées dans « Apprendre », dans la langue de l'écran. Le projet ouvert ne change pas. */
  lesson(): Promise<Lesson | null>;
  /** Projets récents, épinglés d'abord, puis du plus récent au plus ancien. Web : les projets gardés par le navigateur. */
  recent(): Promise<Recent[]>;
  openRecent?(path: string): Promise<Project>;
  forgetRecent?(path: string): Promise<void>;
  pinRecent?(path: string, pinned: boolean): Promise<void>;
  renameRecent?(path: string, stem: string): Promise<void>;
  /** Une copie à côté du projet : nouvelle version du dossier, ou même schéma pour un autre client. Web : un nouveau
   * projet de la liste. */
  duplicateRecent?(path: string, mode: 'version' | 'client', date: string, stem: string): Promise<Project>;
  /** Web : télécharge le fichier `.unifil` d'un projet de la liste, sans l'ouvrir. */
  downloadRecent?(path: string, stem: string): Promise<void>;
  revealRecent?(path: string): Promise<void>;
  /** Met un projet de la liste dans la corbeille d'Unifil (desktop : son fichier) ; renvoie son identifiant dans la
   * corbeille, pour « Annuler ». */
  trashRecent?(path: string): Promise<string>;
  /** La corbeille, les plus récemment supprimés d'abord ; ceux de plus de 30 jours sont effacés en la lisant. */
  trash(): Promise<Trashed[]>;
  /** Remet un projet de la corbeille en tête de la liste (desktop : dans son dossier). Le projet ouvert ne change pas ;
   * renvoie `null`. */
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
  /** Ce que contient un modèle : schéma, plan et circuits. `personal` : `key` est l'identifiant d'un modèle personnel. */
  viewTemplate(key: string, personal: boolean): Promise<TemplateContent | null>;
  /** Garde l'installation du projet ouvert comme modèle personnel, sans son cartouche (docs/adr/0007-modeles-personnels.md).
   * Renvoie la réponse du cœur : un refus (`empty_template`, `template_too_large`) n'écrit rien. */
  saveTemplate(name: string): Promise<Reply>;
  /** Renomme un modèle personnel ; le cœur réécrit son contenu. */
  renameTemplate(id: string, name: string): Promise<Reply>;
  /** Supprime un modèle personnel. Les projets commencés à partir de lui ne changent pas. */
  deleteTemplate(id: string): Promise<void>;
  /** Un projet, vide ou à partir d'un modèle (intégré : `template` ; personnel : son identifiant `personal`), avec
   * « Mes informations » dans le cartouche. Desktop : dans un nouveau fichier ; le projet en cours est déjà enregistré.
   * Web : un nouveau projet de la liste, gardé dès sa première modification. */
  newProject(date: string, stem: string, template?: string | null, personal?: string | null): Promise<Project>;
  /** Ouvre un fichier choisi par l'utilisateur ; `null` s'il annule. */
  open(): Promise<Project | null>;
  /** Un nouveau projet à partir d'un fichier Trikker choisi par l'utilisateur (docs/adr/0030-import-trikker.md) ;
   * `null` s'il annule. Desktop : dans un nouveau fichier, nommé comme le fichier Trikker ; le projet en cours est déjà
   * enregistré. Web : un nouveau projet de la liste. Ce qui a été approché est dans `reply.report`. */
  openTrikker(date: string): Promise<Project | null>;
  /** Web : ouvre un fichier glissé sur la page, comme un nouveau projet de la liste. */
  openFile?(file: File): Promise<Project>;
  /** Desktop : écrit le projet dans son fichier (appelé peu après chaque changement). Web : rien à faire. */
  save(): Promise<Project>;
  /** Desktop : enregistre une copie ailleurs, qui devient le projet ouvert. Web : télécharge le fichier. `null` si annulé. */
  saveAs(stem: string): Promise<Project | null>;
  /** Produit le PDF du dossier, ou des seules étiquettes des tableaux (`labels`). Desktop : l'enregistre où l'utilisateur choisit et renvoie le nom du fichier
   * (`null` s'il annule). Web : le télécharge et renvoie `null`. */
  exportPdf(stem: string, labels?: boolean): Promise<string | null>;
  /** Enregistre une image PNG de la vue 3D ; répond le nom du fichier (desktop), ou `null`. */
  saveImage(stem: string, image: Blob): Promise<string | null>;
  /** Produit le fichier Trikker (`.trik`) du projet. Desktop : l'enregistre où l'utilisateur choisit ; `null` s'il annule.
   * Web : le télécharge (`name` vaut `null`). `report` : ce qui a été approché (docs/adr/0029-export-trikker.md). */
  exportTrikker(stem: string, date: string, lang: string): Promise<{ name: string | null; report: TrikkerNote[] } | null>;
  /** Les dessins du projet ouvert. Web : celui du navigateur, pour la planche de l'accueil. */
  preview(): Promise<Preview | null>;
  /** Taille de toute l'interface, de 1 à 1,5. */
  setZoom(scale: number): Promise<void>;
  /** Ouvre une source officielle du RGIE (`rules::SOURCE_SITES`) dans le navigateur. Desktop : refusée par Rust
   * si l'adresse n'est pas sur un site officiel. */
  openSource(url: string): Promise<void>;
  /** Ouvre le site de l'auteur (`AUTHOR_SITE`, about.ts) dans le navigateur. */
  openAuthorSite(): Promise<void>;
}

// Projets du web (docs/adr/0046-plusieurs-projets-sur-le-web.md) : autant qu'on veut, chacun dans IndexedDB, base
// `unifil-web` : son document (texte JSON) dans le magasin `document`, par identifiant de projet, et ce que l'accueil
// en montre (adresse, client, état, miniature…) dans le magasin `projects`, sous le même identifiant. Les images des
// fonds de plan, trop lourdes pour `localStorage` (environ 5 Mo), sont dans `pictures`, par clé ; une clé naît du
// contenu de l'image, donc deux projets peuvent partager la même (docs/adr/0018-fond-de-plan.md,
// docs/adr/0021-copie-de-secours.md).
const WEB_DB = 'unifil-web';
const PICTURE_STORE = 'pictures';
const DOCUMENT_STORE = 'document';
const PROJECT_STORE = 'projects';
// Corbeille du web (docs/adr/0034-corbeille-des-projets.md) : par identifiant, le fichier `.unifil` complet (images
// comprises) et ce que la section « Corbeille » en montre.
const TRASH_STORE = 'trash';
const TRASH_DAYS = 30;
type WebTrashed = Trashed & { file: string };
// Avant plusieurs projets, le seul document du web, sous cette clé du magasin `document` : repris au démarrage comme
// premier projet de la liste, puis effacé une fois relu à l'identique.
const LEGACY_KEY = 'current';
// Repli si IndexedDB refuse (docs/adr/0021-copie-de-secours.md) : le document du projet ouvert (`WEB_STORE`), son
// identifiant et son résumé. Un document présent ici est toujours le plus récent : on n'y écrit que quand IndexedDB
// échoue, et on l'efface dès qu'IndexedDB l'a relu à l'identique. Sans identifiant, c'est l'ancien projet unique.
const WEB_STORE = 'unifil-web-document';
const WEB_STORE_ID = 'unifil-web-document-id';
const WEB_STORE_SUMMARY = 'unifil-web-document-summary';
// Le dernier projet ouvert : rouvert au démarrage (un rechargement dans un projet y revient).
const WEB_LAST = 'unifil-web-last';
const WEB_PROFILE = 'unifil-profile';
// Modèles personnels du web : `StoredTemplate[]`, les plus récents d'abord. Le cœur relit chacun avant de s'en servir.
const WEB_TEMPLATES = 'unifil-templates';
// Même limite que `file::MAX_FILE_BYTES` dans le cœur, vérifiée avant de lire le fichier en mémoire.
const MAX_FILE_BYTES = 40 * 1024 * 1024;

/** Ce que l'accueil du web montre d'un projet, gardé à côté de son document pour ne pas relire chaque document. */
interface WebProject {
  id: string;
  address: string;
  client: string;
  number: string;
  version: string;
  circuits: number;
  errors: number;
  pinned: boolean;
  /** Dernière modification, en secondes depuis 1970. */
  modified: number;
  thumbnail: string | null;
  /** Les clés des images que montre le document : une image qu'aucun projet ne montre quitte le navigateur. */
  pictures: string[];
  /** Téléchargé depuis sa dernière modification. */
  downloaded: boolean;
}
const isWebProject = (x: unknown): x is WebProject => {
  const p = x as WebProject;
  return typeof p?.id === 'string' && typeof p.modified === 'number' && Array.isArray(p.pictures);
};

let webDb: Promise<IDBDatabase> | null = null;
function database(): Promise<IDBDatabase> {
  webDb ??= new Promise((resolve, reject) => {
    // Version 1 : les images seules ; 2 : le document aussi ; 3 : la corbeille ; 4 : plusieurs projets.
    const r = indexedDB.open(WEB_DB, 4);
    r.onupgradeneeded = () => {
      for (const s of [PICTURE_STORE, DOCUMENT_STORE, TRASH_STORE, PROJECT_STORE]) if (!r.result.objectStoreNames.contains(s)) r.result.createObjectStore(s);
    };
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
    r.onblocked = () => reject(new Error('blocked')); // un autre onglet garde l'ancienne version ouverte
  });
  return webDb;
}
/** Une transaction sur un ou plusieurs magasins. Une écriture ne compte qu'une fois la transaction terminée
 * (`oncomplete`), pas à la seule réponse de la requête. */
function transact(names: string[], mode: IDBTransactionMode, run: (tx: IDBTransaction) => void): Promise<void> {
  return database().then((db) => new Promise<void>((resolve, reject) => {
    const tx = db.transaction(names, mode);
    run(tx);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
    tx.onabort = () => reject(tx.error ?? new Error('aborted'));
  }));
}
function store<T>(name: string, mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  let result: T;
  return transact([name], mode, (tx) => {
    const r = run(tx.objectStore(name));
    r.onsuccess = () => { result = r.result; };
  }).then(() => result);
}
const pictures = <T>(mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>) => store(PICTURE_STORE, mode, run);
const readDocument = (id: string) => store<unknown>(DOCUMENT_STORE, 'readonly', (s) => s.get(id)).then((v) => (typeof v === 'string' ? v : null));
const readSummary = (id: string) => store<unknown>(PROJECT_STORE, 'readonly', (s) => s.get(id)).then((v) => (isWebProject(v) ? v : null));
const writeSummary = (p: WebProject) => store(PROJECT_STORE, 'readwrite', (s) => s.put(p, p.id));
/** Le document et son résumé, dans une seule transaction : l'un n'est jamais écrit sans l'autre. */
const writeProject = (text: string, p: WebProject) => transact([DOCUMENT_STORE, PROJECT_STORE], 'readwrite', (tx) => {
  tx.objectStore(DOCUMENT_STORE).put(text, p.id);
  tx.objectStore(PROJECT_STORE).put(p, p.id);
});
const deleteProject = (id: string) => transact([DOCUMENT_STORE, PROJECT_STORE], 'readwrite', (tx) => {
  tx.objectStore(DOCUMENT_STORE).delete(id);
  tx.objectStore(PROJECT_STORE).delete(id);
});
/** Les clés des images que montre le document (fonds de plan, images posées et logo du cartouche). */
const shownPictures = (doc: Document) => [
  ...doc.floors.flatMap((f) => [...(f.background ? [f.background.picture] : []), ...(f.images ?? []).map((i) => i.picture)]),
  ...(doc.meta.logo ? [doc.meta.logo.picture] : []),
];
/** Un identifiant de projet du web : l'heure en millisecondes sur 16 chiffres, puis du hasard (deux onglets). */
const newProjectId = () => String(Date.now()).padStart(16, '0') + '-' + Math.random().toString(36).slice(2, 8);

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
    viewTemplate: async (key, personal) => (personal ? JSON.parse(await call<string>('view_template', { id: key })) as Reply : await send({ op: 'view_template', template: key })).template ?? null,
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
    exportPdf: (stem, labels = false) => call<string | null>('export_pdf', { stem, labels }),
    saveImage: async (stem, image) => call<string | null>('save_image', { stem, png: await base64(image) }),
    exportTrikker: (stem, date, lang) => call<{ name: string | null; report: TrikkerNote[] } | null>('export_trikker', { stem, date, lang }),
    examplePreview: async () => (await send({ op: 'preview', template: 'example' })).preview ?? null,
    preview: async () => (await send({ op: 'preview' })).preview ?? null,
    lesson: async () => (await send({ op: 'lesson' })).lesson ?? null,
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
  /** Un second moteur, libéré aussitôt : pour lire un projet qui n'est pas ouvert sans toucher à celui qui l'est. */
  const aside = <T>(run: (dispatch: (request: Request) => Reply) => T): T => {
    const other = new wasm.WasmEngine();
    try {
      return run((request) => JSON.parse(other.dispatch(JSON.stringify(request))) as Reply);
    } finally {
      other.free();
    }
  };
  const today = () => new Date().toISOString().slice(0, 10);

  // Sur le web, chaque projet est gardé dans le navigateur ; le fichier `.unifil` se télécharge et s'ouvre à la
  // demande. On ne réécrit un projet qu'après une requête qui change le document : une lecture, les traductions ou le
  // PDF ne doivent jamais écraser le projet gardé (ils arrivent parfois avant sa reprise).
  const CHANGES: Request['op'][] = ['apply', 'apply_ai', 'undo', 'redo', 'new', 'open', 'import', 'open_trikker', 'duplicate', 'background', 'image', 'logo'];
  // Requêtes qui commencent un autre projet : celui qui est ouvert est d'abord écrit, et le nouveau reçoit son
  // identifiant. Aucune ne remplace un projet gardé.
  const SWITCH: Request['op'][] = ['new', 'open', 'open_trikker', 'duplicate'];

  /** Le projet que tient le moteur ; il n'est dans la liste qu'après sa première modification. */
  let current: string = newProjectId();
  // Démonstration ouverte : le moteur tient l'exemple, et rien ne s'écrit (document, images, corbeille).
  let demo = false;

  // Le navigateur garde-t-il le projet ? Faux quand IndexedDB et `localStorage` ont tous deux refusé : l'interface
  // le dit tant que dure le problème (rien ne se perd en silence).
  let keptOk = true;
  let onKept: ((kept: boolean) => void) | null = null;
  const setKept = (ok: boolean) => {
    if (ok === keptOk) return;
    keptOk = ok;
    onKept?.(ok);
  };

  /** Le résumé d'un projet d'après sa vue ; l'épingle et la miniature se gardent d'une écriture à l'autre. */
  const summarize = (id: string, view: View, keep: WebProject | null, thumbnail: string | null | undefined, downloaded: boolean): WebProject => ({
    id,
    address: view.address,
    client: view.document.meta.client,
    number: view.document.meta.number,
    version: view.document.meta.version,
    circuits: view.document.circuits.length,
    errors: view.findings.filter((f) => f.severity === 'error').length,
    pinned: keep?.pinned ?? false,
    modified: Math.floor(Date.now() / 1000),
    thumbnail: thumbnail === undefined ? keep?.thumbnail ?? null : thumbnail,
    pictures: shownPictures(view.document),
    downloaded,
  });
  /** Le résumé gardé d'un projet : dans IndexedDB, ou dans le repli `localStorage` s'il y est plus récent. */
  const summaryOf = async (id: string) => {
    const local = readLocal();
    if (local?.id === id && local.summary) return local.summary;
    return readSummary(id).catch(() => null);
  };
  /** Le texte gardé d'un projet, même règle que `summaryOf`. */
  const textOf = async (id: string) => {
    const local = readLocal();
    if (local?.id === id) return local.text;
    return readDocument(id).catch(() => null);
  };

  /** Garde un projet : dans IndexedDB, sinon dans `localStorage`. Faux si aucun des deux n'en veut. */
  const storeProject = async (text: string, p: WebProject): Promise<boolean> => {
    try {
      await writeProject(text, p);
      // Une copie de `localStorage` serait plus ancienne, et reprise à sa place au prochain démarrage.
      if (readLocal()?.id === p.id) removeLocal();
      return true;
    } catch {
      return writeLocal(text, p);
    }
  };

  // Écritures du projet ouvert, regroupées et l'une après l'autre : seul le dernier état attend, une ancienne version
  // ne passe jamais après une plus récente, et des clics rapprochés n'encombrent ni le CPU ni IndexedDB.
  const KEEP_DEBOUNCE_MS = 400;
  let waiting: { id: string; view: View } | null = null;
  let keepTimer: ReturnType<typeof setTimeout> | undefined;
  let writer: Promise<void> | null = null;
  const drainDocument = () => {
    if (keepTimer !== undefined) { clearTimeout(keepTimer); keepTimer = undefined; }
    if (waiting === null) return writer ?? Promise.resolve();
    writer ??= (async () => {
      while (waiting !== null) {
        const next = waiting;
        waiting = null;
        // La miniature, d'après le moteur tant qu'il tient ce projet (il le tient : on écrit avant d'en changer).
        const thumbnail = next.id === current && !demo ? call({ op: 'thumbnail' }).file ?? null : undefined;
        const old = await summaryOf(next.id);
        setKept(await storeProject(JSON.stringify(next.view.document), summarize(next.id, next.view, old, thumbnail, false)));
      }
      writer = null;
    })();
    return writer;
  };
  const keepDocument = (view: View) => {
    waiting = { id: current, view };
    if (keepTimer !== undefined) clearTimeout(keepTimer);
    keepTimer = setTimeout(() => { keepTimer = undefined; void drainDocument(); }, KEEP_DEBOUNCE_MS);
  };
  const flushOnLeave = () => {
    if (waiting !== null) void drainDocument();
  };
  if (typeof window !== 'undefined') {
    window.addEventListener('pagehide', flushOnLeave);
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'hidden') flushOnLeave();
    });
  }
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
  /** Les images gardées que montre un document ; une image perdue ne coûte que le fond de son niveau. */
  const picturesOf = async (doc: Document) => {
    const found: Record<string, string> = {};
    for (const key of shownPictures(doc)) {
      const data = await pictures<string | undefined>('readonly', (s) => s.get(key)).catch(() => undefined);
      if (typeof data === 'string') { found[key] = data; kept.add(key); }
    }
    return found;
  };
  // Au démarrage, les images qu'aucun projet gardé ne montre quittent le navigateur (poste partagé, projet supprimé).
  // Si la liste des projets ne se lit pas, rien ne part.
  const forgetPictures = async () => {
    const all = await store<unknown[]>(PROJECT_STORE, 'readonly', (s) => s.getAll());
    const shown = new Set(all.filter(isWebProject).flatMap((p) => p.pictures));
    for (const k of readLocal()?.summary?.pictures ?? []) shown.add(k);
    const open = call({ op: 'get' }).view?.document;
    if (open) for (const k of shownPictures(open)) shown.add(k);
    const keys = await pictures<IDBValidKey[]>('readonly', (s) => s.getAllKeys());
    for (const k of keys) {
      if (shown.has(String(k))) continue;
      await pictures('readwrite', (s) => s.delete(k));
      kept.delete(String(k));
    }
  };
  /** Reprend un document gardé dans le moteur, avec ses images. `null` s'il est illisible ou refusé par le cœur ; le
   * moteur garde alors le projet qu'il tenait. */
  const resume = async (saved: string) => {
    try {
      const document = JSON.parse(saved) as Document;
      const loaded = call({ op: 'load', document, pictures: await picturesOf(document) });
      return loaded.ok ? call({ op: 'get' }) : null;
    } catch {
      return null;
    }
  };
  /** Le fichier `.unifil` complet d'un projet (images comprises), tel qu'un téléchargement. */
  const fileOf = async (id: string): Promise<string | undefined> => {
    if (id === current && !demo) return call({ op: 'save' }).file;
    const text = await textOf(id);
    if (text === null) return undefined;
    try {
      const document = JSON.parse(text) as Document;
      const found = await picturesOf(document);
      return aside((d) => (d({ op: 'load', document, pictures: found }).ok ? d({ op: 'save' }).file : undefined));
    } catch {
      return undefined;
    }
  };
  /** Le projet a été téléchargé : sa carte ne dit plus « Pas encore téléchargé ». */
  const markDownloaded = async (id: string) => {
    await drainDocument();
    const s = await summaryOf(id);
    if (s && !s.downloaded) await storeProjectSummary({ ...s, downloaded: true });
  };
  const storeProjectSummary = async (p: WebProject) => {
    const local = readLocal();
    if (local?.id === p.id) { writeLocal(local.text, p); return; }
    try {
      await writeSummary(p);
    } catch {
      throw new FileError('file_write_failed');
    }
  };

  const send = async (request: Request) => {
    if (demo) return call(request);
    const switching = SWITCH.includes(request.op);
    // Le projet ouvert est écrit avant que le moteur passe à un autre.
    if (switching) await drainDocument();
    const reply = call(request);
    if (!reply.ok || !reply.view) return reply;
    if (switching) {
      current = newProjectId();
      setLast(current);
    }
    // Un projet vide n'est gardé, et n'apparaît dans la liste, qu'à sa première modification.
    const blank = request.op === 'new' && !request.template && !request.template_file;
    if (CHANGES.includes(request.op) && !blank) {
      keepDocument(reply.view);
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
    // Un fichier ouvert devient un nouveau projet de la liste ; aucun projet gardé n'est remplacé.
    return { reply: await send({ op: 'open', file: await file.text() }), name: null };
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

  /** Ramène l'ancien projet unique (clé `current`, ou repli `localStorage` sans identifiant) comme un projet de la
   * liste. L'ancienne place n'est effacée qu'une fois le projet relu à l'identique ; sinon il y reste, et sera repris
   * au prochain démarrage. */
  const migrate = async () => {
    const local = readLocal();
    if (local) {
      const loaded = await resume(local.text);
      if (loaded?.view) {
        const id = local.id ?? newProjectId();
        const p = summarize(id, loaded.view, local.summary, call({ op: 'thumbnail' }).file ?? null, local.summary?.downloaded ?? false);
        if (await moveToIndexedDb(local.text, p)) {
          removeLocal();
          // L'ancien projet unique, plus récent ici que dans IndexedDB : sa copie d'IndexedDB est dépassée.
          if (local.id === null) await store(DOCUMENT_STORE, 'readwrite', (s) => s.delete(LEGACY_KEY)).catch(() => undefined);
        }
        if (local.id === null || !getLast()) setLast(id);
      }
    }
    const legacy = await readDocument(LEGACY_KEY).catch(() => null);
    if (legacy === null) return;
    const loaded = await resume(legacy);
    if (!loaded?.view) return; // illisible : laissé tel quel, rien n'est effacé
    const id = newProjectId();
    const p = summarize(id, loaded.view, null, call({ op: 'thumbnail' }).file ?? null, false);
    if (await moveToIndexedDb(legacy, p)) await store(DOCUMENT_STORE, 'readwrite', (s) => s.delete(LEGACY_KEY)).catch(() => undefined);
    if (!getLast()) setLast(id);
  };

  const bridge: CoreBridge = {
    target: 'web',
    send,
    init: async (date) => {
      demo = false;
      await migrate().catch(() => undefined);
      // Le dernier projet ouvert revient dans le moteur : un rechargement dans un projet y revient. Sinon un projet
      // neuf, qui n'est écrit qu'à sa première modification.
      const last = getLast();
      const text = last ? await textOf(last) : null;
      const loaded = text === null ? null : await resume(text);
      if (loaded && last) current = last;
      else {
        current = newProjectId();
        call({ op: 'new', date, profile: getProfile() });
      }
      // Une image restée là n'est qu'une copie de trop : on ne bloque pas le démarrage pour elle.
      await forgetPictures().catch(() => undefined);
      return call({ op: 'get' });
    },
    startup: async () => ({ opened: null, unclean: null, unclean_name: null, recovery: null }),
    onKept: (handler) => { onKept = handler; handler(keptOk); },
    home: async () => {
      await drainDocument();
      if (!demo) return null;
      // En quittant la démonstration, le moteur reprend le dernier projet ouvert, comme au démarrage.
      return { reply: await bridge.init(today()), name: null };
    },
    examplePreview: async () => {
      const file = (await import('./demo/demo.unifil?raw')).default;
      return aside((d) => (d({ op: 'open', file }).ok ? d({ op: 'preview' }).preview ?? null : null));
    },
    lesson: async () => call({ op: 'lesson' }).lesson ?? null,
    openDemo: async () => {
      // Ce qui attend d'être écrit l'est d'abord : le projet ouvert est à jour avant que le moteur change.
      await drainDocument();
      const file = (await import('./demo/demo.unifil?raw')).default;
      demo = true;
      const reply = call({ op: 'open', file });
      if (!reply.ok) demo = false;
      return { reply, name: null };
    },
    recent: async () => {
      await drainDocument();
      const all = (await store<unknown[]>(PROJECT_STORE, 'readonly', (s) => s.getAll()).catch(() => [] as unknown[])).filter(isWebProject);
      const local = readLocal();
      const list = local?.id && local.summary ? [local.summary, ...all.filter((p) => p.id !== local.id)] : all;
      return list
        .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.modified - a.modified || b.id.localeCompare(a.id))
        .map((p) => ({
          path: p.id, name: '', folder: '', address: p.address, client: p.client, number: p.number, version: p.version,
          circuits: p.circuits, errors: p.errors, pinned: p.pinned, modified: p.modified, exists: true, thumbnail: p.thumbnail,
          downloaded: p.downloaded,
        }));
    },
    openRecent: async (id) => {
      await drainDocument();
      if (id === current && !demo) return { reply: call({ op: 'get' }), name: null };
      const text = await textOf(id);
      const loaded = text === null ? null : await resume(text);
      if (!loaded) throw new FileError(text === null ? 'file_read_failed' : 'file_damaged');
      demo = false;
      current = id;
      setLast(id);
      return { reply: loaded, name: null };
    },
    pinRecent: async (id, pinned) => {
      await drainDocument();
      const s = await summaryOf(id);
      if (s) await storeProjectSummary({ ...s, pinned });
    },
    duplicateRecent: async (id, mode, date) => {
      const file = await fileOf(id);
      if (file === undefined) throw new FileError('file_read_failed');
      return { reply: await send({ op: 'duplicate', file, mode, date }), name: null };
    },
    downloadRecent: async (id, stem) => {
      await drainDocument();
      const file = await fileOf(id);
      if (file === undefined) throw new FileError('file_write_failed');
      download(file, stem + '.unifil', 'application/octet-stream');
      if (id === current && !demo) call({ op: 'saved' });
      await markDownloaded(id);
    },
    trashRecent: async (id) => {
      await drainDocument();
      // Le fichier complet, tel qu'un téléchargement : le cœur le relira pour le restaurer.
      const file = await fileOf(id);
      if (file === undefined) throw new FileError('trash_failed');
      const s = await summaryOf(id);
      const kept = await trashed();
      let n = Date.now();
      while (kept.some((x) => x.id === String(n).padStart(16, '0'))) n++;
      const entry: WebTrashed = {
        id: String(n).padStart(16, '0'), name: '', folder: '', address: s?.address ?? '', client: s?.client ?? '',
        deleted: Math.floor(Date.now() / 1000), thumbnail: s?.thumbnail ?? null, file,
      };
      try {
        await store(TRASH_STORE, 'readwrite', (st) => st.put(entry, entry.id));
      } catch {
        throw new FileError('trash_failed'); // rien n'est effacé tant que la corbeille ne l'a pas
      }
      try {
        await deleteProject(id);
      } catch {
        // Le projet reste dans la liste : il ne doit pas être aussi dans la corbeille.
        await store(TRASH_STORE, 'readwrite', (st) => st.delete(entry.id)).catch(() => undefined);
        throw new FileError('trash_failed');
      }
      if (readLocal()?.id === id) removeLocal();
      if (getLast() === id) clearLast();
      // Le moteur ne garde pas le projet supprimé : un projet neuf, qui n'est écrit qu'à sa première modification.
      // Ses images sont dans son fichier, à la corbeille ; celles qui restent à côté partent au prochain démarrage.
      if (id === current && !demo) {
        current = newProjectId();
        call({ op: 'new', date: today(), profile: getProfile() });
      }
      return entry.id;
    },
    trash: async () => (await trashed()).map(({ file: _file, ...shown }) => shown),
    restoreTrash: async (id) => {
      const entry = (await trashed()).find((x) => x.id === id);
      if (!entry) throw new FileError('trash_failed');
      // Relu par le cœur comme tout fichier, dans un second moteur : il devient un nouveau projet de la liste, sans
      // toucher au projet ouvert. Il ne quitte la corbeille qu'une fois gardé.
      const read = aside((d) => {
        const opened = d({ op: 'open', file: entry.file });
        if (!opened.ok || !opened.view) return null;
        const found = shownPictures(opened.view.document).map((key) => [key, d({ op: 'picture', key }).file] as const);
        return { view: opened.view, found, thumbnail: d({ op: 'thumbnail' }).file ?? null };
      });
      if (!read) throw new FileError('file_damaged');
      try {
        for (const [key, url] of read.found) {
          if (url) await pictures('readwrite', (s) => s.put(url.slice(url.indexOf(',') + 1), key));
        }
        await writeProject(JSON.stringify(read.view.document), summarize(newProjectId(), read.view, null, read.thumbnail, false));
      } catch {
        throw new FileError('trash_failed');
      }
      await store(TRASH_STORE, 'readwrite', (s) => s.delete(id));
      return null;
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
    viewTemplate: async (key, personal) => {
      const file = personal ? storedTemplates().find((x) => x.id === key)?.file : null;
      if (file === undefined) throw new FileError('template_read_failed');
      return call(personal ? { op: 'view_template', template_file: file } : { op: 'view_template', template: key }).template ?? null;
    },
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
    // Un nouveau projet s'ajoute à la liste ; celui qui était ouvert est déjà gardé.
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
      const reply = await send({ op: 'saved' });
      if (!demo) await markDownloaded(current).catch(() => undefined);
      return { reply, name: null };
    },
    exportPdf: async (stem, labels = false) => {
      const pdf = call({ op: labels ? 'pdf_labels' : 'pdf' }).file;
      if (pdf === undefined) throw new FileError('pdf_write_failed');
      download(pdf, stem + '.pdf', 'application/pdf');
      return null;
    },
    saveImage: async (stem, image) => { download(image, stem + '.png', 'image/png'); return null; },
    exportTrikker: async (stem, date, lang) => {
      const reply = call({ op: 'trikker', date, lang });
      if (reply.file === undefined) throw new FileError('file_write_failed');
      download(reply.file, stem + '.trik', 'application/octet-stream');
      return { name: null, report: reply.report ?? [] };
    },
    preview: async () => call({ op: 'preview' }).preview ?? null,
    // Le zoom CSS agrandit toute la page ; les navigateurs actuels le reportent sur les coordonnées des clics.
    // Le zoom CSS agrandit aussi `100vh` : `--text-zoom` permet à la fenêtre de l'application de garder la hauteur de
    // l'écran (`#app`, App.svelte). Sinon, à 150 %, le bas de l'écran (barre d'état, pied de la fiche) sortait de la fenêtre.
    // Jusqu'à 200 % (WCAG 1.4.4).
    setZoom: async (scale) => { const z = String(Math.min(2, Math.max(1, scale))); document.documentElement.style.zoom = z; document.documentElement.style.setProperty('--text-zoom', z); },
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

/** Le repli `localStorage` : le texte, l'identifiant (`null` pour l'ancien projet unique) et le résumé du projet. */
function readLocal(): { text: string; id: string | null; summary: WebProject | null } | null {
  try {
    const text = localStorage.getItem(WEB_STORE);
    if (text === null) return null;
    let summary: WebProject | null = null;
    try {
      const s: unknown = JSON.parse(localStorage.getItem(WEB_STORE_SUMMARY) ?? 'null');
      if (isWebProject(s)) summary = s;
    } catch {
      /* résumé illisible : refait à la reprise */
    }
    const id = localStorage.getItem(WEB_STORE_ID);
    return { text, id, summary: summary && summary.id === id ? summary : null };
  } catch {
    return null;
  }
}

function writeLocal(text: string, p: WebProject): boolean {
  try {
    // Une seule place : un autre projet déjà là, plus récent que dans IndexedDB, ne doit pas être écrasé.
    const id = localStorage.getItem(WEB_STORE_ID);
    if (localStorage.getItem(WEB_STORE) !== null && id !== p.id) return false;
    localStorage.setItem(WEB_STORE, text);
    localStorage.setItem(WEB_STORE_ID, p.id);
    localStorage.setItem(WEB_STORE_SUMMARY, JSON.stringify(p));
    return true;
  } catch {
    return false;
  }
}

function removeLocal() {
  try {
    localStorage.removeItem(WEB_STORE);
    localStorage.removeItem(WEB_STORE_ID);
    localStorage.removeItem(WEB_STORE_SUMMARY);
  } catch {
    /* stockage indisponible : le document y reste, il sera repris au prochain démarrage */
  }
}

function getLast(): string | null {
  try {
    return localStorage.getItem(WEB_LAST);
  } catch {
    return null;
  }
}
function setLast(id: string) {
  try {
    localStorage.setItem(WEB_LAST, id);
  } catch {
    /* sans stockage, le démarrage ouvre un projet neuf */
  }
}
function clearLast() {
  try {
    localStorage.removeItem(WEB_LAST);
  } catch {
    /* rien à faire */
  }
}

/** Écrit un projet dans IndexedDB et relit son document : vrai s'il y est à l'identique. */
async function moveToIndexedDb(text: string, p: WebProject): Promise<boolean> {
  try {
    await writeProject(text, p);
    return (await readDocument(p.id)) === text;
  } catch {
    return false;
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

function base64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(',')[1] ?? '');
    reader.onerror = () => reject(new FileError('image_write_failed'));
    reader.readAsDataURL(blob);
  });
}

function download(text: BlobPart, name: string, type: string) {
  // Projet en `octet-stream` : sinon certains navigateurs renomment le fichier en `.json`.
  const url = URL.createObjectURL(new Blob([text], { type }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 0);
}
