// Miroir TypeScript des structures du cœur (crates/core-model). Le cœur fait foi.

export type Id = number;
export type Network = 'mono230' | 'bi230' | 'tri230' | 'tri400_n';

export type DifferentialType = 'A' | 'B' | 'F';
/** `name` (format 20) : un nom libre, 40 caractères au plus, jamais une majuscule seule ; absent quand il est vide. */
export interface Differential { id: Id; sensitivity_ma: number; kind: DifferentialType; rating_a: number; parent: Id | null; board: Id; name?: string }
/** Longueur maximale du nom d'un différentiel (`MAX_DIFFERENTIAL_NAME`). */
export const MAX_DIFFERENTIAL_NAME = 40;
export type Curve = 'B' | 'C' | 'D';
/** La fonction différentielle d'un disjoncteur différentiel (un appareil, un circuit). */
export interface Rcd { sensitivity_ma: number; kind: DifferentialType }
/** Le câble propre au tronçon qui mène à un point ; conducteurs et conducteur de protection suivent le circuit. */
/** `in_conduit` (format 21) : dans un tube, quelle que soit la pose ; absent du fichier quand faux. */
export interface Segment { cable: string; section_x10: number; laying: string; in_conduit?: boolean; length_m: number | null }
/** Un tableau (docs/adr/0010-tableaux.md) : le principal (`feed` nul) ou un sous-tableau alimenté par un circuit. */
export interface Board { id: Id; name: string; feed: Id | null }
/** Le câble du compteur au tableau principal, et le calibre du disjoncteur du gestionnaire de réseau s'il est connu. */
/** Câble du gestionnaire de réseau, de la rue au compteur (model.rs, `StreetCable`). `conductors` vide : selon le réseau. */
export interface StreetCable { cable: string; section_x10: number; conductors: number | null; laying: string; in_conduit?: boolean }
/** L'arrivée (model.rs, `Supply`). La partie du gestionnaire se dessine dès que `street` ou `meter_breaking_ka_x10` est indiqué. */
export interface Supply {
  cable: string; section_x10: number; laying: string; in_conduit?: boolean; meter_a: number | null;
  conductors: number | null; fire_class: string | null; street: StreetCable | null; meter_breaking_ka_x10: number | null;
  /** En dixièmes d'ohm. */
  earth_ohm_x10: number | null;
}
/** Un élément d'une dérivation (format 18) : prise, luminaire, appareil, transformateur, ou commande (`control_*`) posée
 * avant les luminaires et appareils fixes qu'elle commande. `intermediates` : E9 d'un
 * `control_two_way` (0 à 4, 0 ailleurs) ; `split` : luminaires sur la première sortie d'un `control_double` (1 ailleurs).
 * `volts_in`, `volts_out` (1 à 1000 V) et `power_w` (1 à 20 000 W) : les trois valeurs d'un `transformer`, écrites sous son
 * symbole ; absents (0) pour tout autre genre. `note` : une courte note libre, une ligne de texte, 40 caractères au plus,
 * sans espace aux bouts ; absente quand elle est vide. Toujours du texte, jamais du HTML (docs/adr/0026-transformateur-et-texte-libre.md). */
export interface Point { id: Id; kind: string; quantity: number; side_by_side: boolean; per_box: number; intermediates: number; split: number; earth: boolean; child_safe: boolean; waterproof: boolean; switched: boolean; controlled?: boolean; volts_in?: number; volts_out?: number; power_w?: number; note?: string }
/** Longueur maximale d'une note (`MAX_NOTE_CHARS`). */
export const MAX_NOTE_CHARS = 40;
/** Une dérivation : une ligne qui part du fil du circuit, ses éléments à la suite (jamais vide, 8 au plus). Le câble propre
 * et l'appareil de tableau sont ceux de la dérivation. `buttons` : boutons-poussoirs de son télérupteur (`device` vaut
 * `teleswitch`), de 1 à 10, 2 quand on le pose ; ou de sa minuterie (`timer`), de 0 à 10, 1 quand on la pose (format 19) ;
 * 0 sans l'un ni l'autre (docs/adr/0025-telerupteur-et-boutons-poussoirs.md, docs/adr/0028-minuterie-et-prise-commandee.md). */
export interface Branch { id: Id; items: Point[]; segment: Segment | null; device: string | null; buttons: number }
/** `controlled` (format 19) : commandée par l'interrupteur qui la précède sur la dérivation ; absent du fichier quand faux. */
export type SocketOption = 'earth' | 'child_safe' | 'waterproof' | 'switched' | 'controlled';
export interface Circuit {
  id: Id; name: string; differential: Id; breaker_a: number; section_x10: number; three_phase: boolean; cable: string; laying: string;
  curve: Curve; breaking_ka_x10: number; rcd: Rcd | null; conductors: number | null; protective: boolean; fire_class: string | null; length_m: number | null;
  branches: Branch[];
  /** Dans un tube (format 21), quelle que soit la pose, jamais aérien ; absent du fichier quand faux. */
  in_conduit?: boolean;
  /** Matériau du tube (format 20), une clé de `View.conduits`, seulement pour un câble dans un tube ; absent sinon. */
  conduit?: string | null;
}
export interface Meta { street: string; house: string; postcode: string; city: string; country: string; client: string; client_street: string; client_house: string; client_postcode: string; client_city: string; client_country: string; responsible: string; quality: string; vat: string; responsible_street: string; responsible_house: string; responsible_postcode: string; responsible_city: string; responsible_country: string; organism: string; number: string; version: string; date: string; a3: boolean;
  /** Sensibilités écrites en mA (« Δ300mA ») plutôt qu'en A (« Δ0,3A ») ; format 21, absent du fichier quand faux. */
  milliamps?: boolean }
// Plan de position : tout est en centimètres entiers, de 0 à 10 000 (plan.rs, model.rs).
/** Un mur extérieur (30 cm) ou une cloison (10 cm, et tout mur d'un fichier plus ancien) ; ses bouts sont sur son axe. */
export type WallKind = 'exterior' | 'partition';
export interface Wall { id: Id; x1: number; y1: number; x2: number; y2: number; kind: WallKind }
export interface Room { id: Id; name: string; x: number; y: number }
/** Ce qu'un symbole du plan représente : un tableau, un des éléments d'un point (une commande comprise : les deux E7
 * d'un va-et-vient), un des interrupteurs intermédiaires (E9) d'un `control_two_way`, ou un des boutons-poussoirs (E13)
 * du télérupteur d'une dérivation. */
export type Placed = { t: 'board'; board: Id } | { t: 'point'; point: Id } | { t: 'intermediate'; point: Id } | { t: 'button'; branch: Id };
export interface Placement { id: Id; what: Placed; x: number; y: number; angle: number }
export type OpeningKind = 'door' | 'window' | 'garage';
/** Une ouverture appartient à un mur : `at` est la distance du départ du mur à son bord le plus proche. */
export interface Opening { id: Id; wall: Id; kind: OpeningKind; at: number; width_cm: number; flip: number }
/** Droit, en angle (deux volées et un palier), ou en colimaçon (`width_cm` est alors le diamètre). */
export type StairShape = 'straight' | 'quarter' | 'spiral';
export interface Stair { id: Id; x: number; y: number; width_cm: number; length_cm: number; angle: number; shape: StairShape; length2_cm: number; mirror: boolean }
/** Un meuble ou un sanitaire, repère du plan ; jamais un appareil électrique (ceux-ci sont des points). */
export interface Furniture { id: Id; kind: string; x: number; y: number; width_cm: number; depth_cm: number; angle: number }
/** Une image sous le niveau, pour décalquer (docs/adr/0018-fond-de-plan.md). L'image elle-même est gardée à part, par sa clé
 * `picture` ; `x`, `y` : son centre sur le plan (cm) ; `scale` : centimètres par pixel ; `angle` : degrés, sens horaire. */
export interface Background { picture: string; width_px: number; height_px: number; x: number; y: number; scale: number; angle: number }
/** Une image posée sur le plan et imprimée (format 20) : un JPEG gardé à part, par sa clé ; `x`, `y` : son centre (cm) ;
 * `width_cm` : sa largeur, sa hauteur suit l'image ; `angle` : degrés, sens horaire ; `mirror` : retournée. */
export interface PlanImage { id: Id; picture: string; width_px: number; height_px: number; x: number; y: number; width_cm: number; angle: number; mirror: boolean }
/** Une zone colorée du plan (format 20), à demi transparente, imprimée ; `color` : une clé de `PlanScene.zone_colors`. */
export interface Zone { id: Id; x: number; y: number; width_cm: number; depth_cm: number; angle: number; color: string }
export interface Floor { id: Id; name: string; walls: Wall[]; rooms: Room[]; placements: Placement[]; openings: Opening[]; stairs: Stair[]; furniture: Furniture[]; background?: Background; images?: PlanImage[]; zones?: Zone[] }
export interface Document { format: number; next_id: Id; meta: Meta; network: Network; supply: Supply; surge: boolean; boards: Board[]; differentials: Differential[]; circuits: Circuit[]; floors: Floor[] }

/** Un niveau du plan prêt à dessiner (plan.rs) : l'écran et la feuille imprimée partent des mêmes données. */
/** Comment un symbole se colle à un mur : `turn` degrés amènent son côté mur en haut, son centre est à `offset_cm` de l'axe du mur. */
export interface Mount { turn: number; offset_cm: number }
/** `mention` : clé du mot écrit près du symbole (`mention.spot`). */
export interface PlanItem { id: Id; what: Placed; x: number; y: number; drawing: string; label: string; name: string; angle: number; mount: Mount | null; mention?: string; /** Note libre du point, absente si vide. */ note?: string; label_at: [number, number]; label_anchor: 'start' | 'middle' | 'end' }
export interface ToPlace { what: Placed; drawing: string; label: string; name: string; mention?: string; note?: string; remaining: number; total: number; mount: Mount | null }
export type Stroke = [number, number][];
/** Le mur est effacé de (x1, y1) à (x2, y2), puis `lines` se tracent en trait fin. */
export interface PlanOpening { id: Id; wall: Id; kind: OpeningKind; at: number; width_cm: number; x1: number; y1: number; x2: number; y2: number; /** Épaisseur de son mur. */ wall_cm: number; lines: Stroke[] }
export interface PlanStair { id: Id; x: number; y: number; width_cm: number; length_cm: number; angle: number; shape: StairShape; length2_cm: number; mirror: boolean; outline: Stroke; lines: Stroke[] }
/** `outline` : l'emprise du meuble (où l'on clique) ; `lines` : ce qui se trace en trait fin. */
export interface PlanFurniture { id: Id; kind: string; x: number; y: number; width_cm: number; depth_cm: number; angle: number; outline: Stroke; lines: Stroke[] }
/** Ce que la liste propose : la taille habituelle et le dessin dans une boîte de 40 × 40. */
export interface FurnitureChoice { key: string; width_cm: number; depth_cm: number; icon: Stroke[] }
export interface PlanScene {
  floor: Id;
  walls: (Wall & { length_cm: number; thickness_cm: number })[];
  rooms: Room[];
  openings: PlanOpening[];
  stairs: PlanStair[];
  furniture: PlanFurniture[];
  furniture_choices: FurnitureChoice[];
  /** Le fond du niveau, sans son contenu : l'image se demande une fois (`op: 'picture'`). */
  background: Background | null;
  /** Images et zones du niveau (format 20) ; `corners` : les quatre coins tournés ; `fill` : la couleur en `#rrggbb`. */
  images: (PlanImage & { height_cm: number; corners: Stroke })[];
  zones: (Zone & { fill: string; corners: Stroke })[];
  /** Les couleurs qu'une zone peut prendre : clé, `#rrggbb`. */
  zone_colors: [string, string][];
  items: PlanItem[];
  to_place: ToPlace[];
  /** Comment un nouveau point de ce type se colle au mur, avant d'exister (ajout depuis le plan) ; absent : posé librement. */
  kind_mounts: Record<string, Mount>;
  remaining: number;
  bounds: { x: number; y: number; w: number; h: number };
  symbol_cm: number;
  wall_cm: number;
}

export interface Kind {
  key: string;
  category: string;
  official: string | null;
  socket: boolean;
  light: boolean;
  dedicated: boolean;
  heating: boolean;
  high_power: boolean;
  water: boolean;
  fixed: boolean;
  charger: boolean;
  passive: boolean;
  /** Une commande (famille E, clés `control_*`) : sans numéro, elle commande les luminaires et appareils fixes qui la suivent sur sa dérivation (une prise ferme le groupe). */
  switch: boolean;
  /** Une source d'énergie (panneaux, onduleur) : jamais commandée par un interrupteur de sa dérivation. */
  source: boolean;
}

export interface Finding {
  severity: 'error' | 'warning';
  code: string;
  reference: string;
  verified: boolean;
  circuit: Id | null;
  differential: Id | null;
  value: number;
  limit: number;
}

// Scène de l'unifilaire calculée par le cœur : l'interface dessine ces primitives telles quelles.
export type TargetType = 'meter' | 'board' | 'differential' | 'circuit' | 'branch' | 'point' | 'surge';
export interface Device { key: string; official: string | null; light_only: boolean }
/** `conduit` : les marques de la pose dans un tube (`laying_<key>`, C8 seul officiel) ; `null` : jamais dans un tube (aérien). */
export interface Laying { key: string; official: string; below: boolean; conduit: { key: string; official: string | null } | null }
export interface Target { t: TargetType; id: Id }
/** Un appareil sur le rail (`board_view::Slot`) : rangée et premier module depuis 0, largeur en modules de 17,5 mm. */
export interface BoardSlot {
  kind: 'differential' | 'breaker' | 'rcbo' | 'feed' | 'surge' | 'device';
  target: Target;
  row: number;
  start: number;
  modules: number;
  poles: number;
  letter: string;
  lines: string[];
  device: string;
  cable: string;
  feeds: Id | null;
}
/** La face avant d'un tableau, calculée par le cœur : coffret proposé, place prise et libre. */
export interface BoardFace {
  board: Id;
  name: string;
  fed_by: string;
  rows: number;
  row_modules: number;
  used: number;
  free: number;
  free_percent: number;
  slots: BoardSlot[];
  /** La place libre au bout de chaque rangée, trous laissés par un groupe passé à la rangée suivante compris. */
  spare: { row: number; start: number; modules: number }[];
  /** Le câble qui vient du compteur, pour le tableau principal ; vide pour un sous-tableau. */
  supply: string;
  earth_terminals: number;
}
export interface Scene {
  width: number;
  height: number;
  lines: { x1: number; y1: number; x2: number; y2: number; class: 'wire' | 'bus' | 'ghost' }[];
  contacts: { x: number; y: number }[];
  masks: { x: number; y: number; w: number; h: number }[];
  /** `key` remplace `text` : un mot de l'interface écrit près d'un symbole (`mention.spot`), à traduire. */
  texts: { x: number; y: number; text: string; anchor: 'start' | 'middle' | 'end'; vertical: boolean; bold: boolean; page_ref?: { to: boolean; page: number; detail: string; key?: 'ref.board' | 'ref.feed' }; key?: string }[];
  symbols: { x: number; y: number; scale: number; kind: string; inline: boolean; per_box: number; vertical: boolean; opts: string }[];
  hits: { x: number; y: number; w: number; h: number; target: Target }[];
  /** `preview` : le fil fantôme qui mène, depuis ce « + », là où se branchera l'élément ajouté. Cible `circuit` : nouvelle
   * dérivation (`add_branch`) ; cible `branch` : nouvel élément au bout de la dérivation (`add_item`). */
  plus: { x: number; y: number; r: number; target: Target; preview: { x1: number; y1: number; x2: number; y2: number; class: 'ghost' }[] }[];
  /** Places d'une dérivation dans un circuit (`insert_branch`, `move_branch`, `detach_item`, `detach_group`), en édition seulement. `end` :
   * après la dernière, là où se trouve le « + » du circuit (seulement pour y déposer). */
  inserts: { x: number; y: number; circuit: Id; at: number; end: boolean }[];
  /** Places d'un élément sur une dérivation (`insert_item`, `move_item`, `move_group`), en édition seulement. `end` : après le dernier,
   * là où se trouve le « + » de la dérivation (seulement pour y déposer). */
  /** `would_control` : ce que commanderait un interrupteur ajouté ou déposé là (luminaires et appareils de la dérivation,
   * dans l'ordre), pour le montrer avant ; absent s'il ne commanderait rien (toujours au bout d'une dérivation). */
  item_inserts: { x: number; y: number; branch: Id; at: number; end: boolean; would_control?: Id[] }[];
  /** Places for a circuit on a bus (`insert_circuit`, `move_circuit`), while editing only. */
  circuit_inserts: { x: number; y: number; holder: Id; board: Id; at: number; end: boolean }[];
  /** Places for a differential (`insert_differential`, `move_differential`) : parmi les têtes d'un tableau
   * (`parent` nul) ou sous une tête, while editing only. */
  differential_inserts: { x: number; y: number; board: Id; parent: Id | null; at: number; end: boolean }[];
  legend: string[];
  breaks: { x: number; page: number }[];
  page: number;
  pages: number;
  /** Nom du sous-tableau dessiné sur cette feuille imprimée ; vide pour le tableau principal et à l'écran. */
  board: string;
}

// Une ligne de la liste des circuits : imprimée dans le dossier, et réglable à l'écran (CircuitTable.svelte).
// `holder` : ce qui porte le circuit, un différentiel ou le sous-tableau lui-même (circuit sur son arrivée).
export interface Row { circuit: Id; board: Id; holder: Id; letter: string; name: string; sensitivity_ma: number; differential_type: DifferentialType; breaker_a: number; curve: Curve; rcbo: boolean; poles: number; cable: string; laying: string; content: [string, number][];
  /** Les notes libres des éléments du circuit, dans l'ordre, chacune avec le repère de son point (celui des points commandés pour une commande, vide si elle ne commande rien). */
  notes: { label: string; note: string }[]; feeds: string }

/** « Mes informations » : ce que le responsable des travaux écrit dans chaque cartouche. */
export interface Profile { responsible: string; quality: string; vat: string; street: string; house: string; postcode: string; city: string; country: string }
export const emptyProfile = (): Profile => ({ responsible: '', quality: '', vat: '', street: '', house: '', postcode: '', city: '', country: '' });

/** Le référentiel des règles appliquées et le journal des nouveautés (rules.rs). */
export interface Change { key: string; kind: 'rgie' | 'unifil'; date: string; in_force: string | null; reference: string; source: string; url: string; verified: boolean; rule: string | null }
export interface Reference { book: string; version: string; date: string; url: string; pdf_page_offset: number; rules: { code: string; reference: string; verified: boolean; since: string; page: number }[]; changes: Change[] }

/** Un modèle de départ (templates.rs), avec la miniature de son schéma. `personal` : un modèle enregistré par
 * l'utilisateur (« Mes modèles »), `key` étant alors son identifiant dans l'enveloppe. */
export interface TemplateInfo { key: string; to_verify: boolean; circuits: number; points: number; thumbnail: string; personal?: PersonalTemplate }
/** Ce que le cœur dit d'un modèle personnel : son nom, les constats des règles sur son installation, et
 * `error` s'il n'a pas pu être lu (il ne peut alors qu'être supprimé). */
export interface PersonalTemplate { name: string; errors: number; warnings: number; error: CoreErrorInfo | null }
/** Un modèle personnel tel que l'enveloppe le garde. */
export interface StoredTemplate { id: string; file: string }

// Feuilles du dossier composées par le cœur (dossier.rs) : l'aperçu et le PDF dessinent les mêmes.
export type SheetItem =
  | { t: 'rect'; x: number; y: number; w: number; h: number; stroke: string | null; fill: string | null; width: number }
  | { t: 'line'; x1: number; y1: number; x2: number; y2: number; color: string; width: number }
  | { t: 'text'; x: number; y: number; text: string; size: number; bold: boolean; anchor: 'start' | 'middle' | 'end'; color: string; rotate: number }
  | { t: 'symbol'; x: number; y: number; scale: number; key: string; rotate: number }
  /** Traits d'un même crayon : meubles et cloisons fines du plan de position. */
  | { t: 'strokes'; lines: [number, number][][]; color: string; width: number };
export interface Sheet { width: number; height: number; diagram?: { page: number; x: number; y: number; w: number; h: number }; items: SheetItem[] }

export interface View {
  document: Document;
  /** L'adresse de l'installation sur une ligne, composée par le cœur : sert à nommer le projet. */
  address: string;
  /** `points` : tout élément. Une commande porte les repères des luminaires et appareils qu'elle commande (« A1, A2 », vide si aucun),
   * un appareil branché sur une prise le repère de sa prise. `branches` : pour une dérivation à télérupteur, le repère de ses
   * boutons-poussoirs (ce que le télérupteur commande, « A1, A2 »). */
  labels: { circuits: Record<string, string>; points: Record<string, string>; boards: Record<string, string>; branches: Record<string, string> };
  scene: Scene;
  pages: Scene[];
  rows: Row[];
  sheets: Sheet[];
  /** Le plan de position, une scène par niveau (même ordre que `document.floors`). */
  plans: PlanScene[];
  /** La face avant de chaque tableau (`board_view.rs`) ; vide hors de la vue « Tableau » de l'étape Installation. */
  boards: BoardFace[];
  /** Dessins des symboles par nom : source unique de l'écran et du PDF. */
  symbols: Record<string, string>;
  catalog: Kind[];
  devices: Device[];
  cables: string[];
  layings: Laying[];
  /** Matériaux de tube (format 20) : `text` s'écrit devant le câble ; `legend_key` : expliqué en légende. */
  conduits: { key: string; text: string; legend_key: string | null }[];
  reference: Reference;
  findings: Finding[];
  can_undo: boolean;
  can_redo: boolean;
  /** Le document diffère du dernier fichier ouvert ou enregistré. */
  dirty: boolean;
}

export type Command =
  | { type: 'set_network'; network: Network }
  | { type: 'add_differential'; parent: Id | null; board?: Id | null }
  | { type: 'insert_differential'; parent: Id | null; board?: Id | null; at: number }
  | { type: 'move_differential'; differential: Id; parent: Id | null; at: number }
  | { type: 'set_differential'; differential: Id; sensitivity_ma: number; kind: DifferentialType; rating_a: number }
  | { type: 'remove_differential'; differential: Id }
  | { type: 'add_circuit'; differential: Id }
  | { type: 'insert_circuit'; differential: Id; at: number }
  | { type: 'duplicate_circuit'; circuit: Id }
  | { type: 'move_circuit'; circuit: Id; holder: Id; at: number }
  | { type: 'rename_circuit'; circuit: Id; name: string }
  | { type: 'set_breaker'; circuit: Id; amps: number }
  | { type: 'set_section'; circuit: Id; section_x10: number }
  | { type: 'set_three_phase'; circuit: Id; on: boolean }
  | { type: 'remove_circuit'; circuit: Id }
  | { type: 'add_branch'; circuit: Id; kind: string }
  | { type: 'insert_branch'; circuit: Id; kind: string; at: number }
  | { type: 'move_branch'; branch: Id; circuit: Id; at: number }
  | { type: 'duplicate_branch'; branch: Id }
  | { type: 'remove_branch'; branch: Id }
  | { type: 'add_item'; branch: Id; kind: string }
  | { type: 'insert_item'; branch: Id; kind: string; at: number }
  | { type: 'move_item'; point: Id; branch: Id; at: number }
  | { type: 'detach_item'; point: Id; circuit: Id; at: number }
  /** Une commande avec son groupe : les commandes en série et ce qu'elles commandent (les deux sorties d'un double allumage). */
  | { type: 'move_group'; point: Id; branch: Id; at: number }
  | { type: 'detach_group'; point: Id; circuit: Id; at: number }
  | { type: 'remove_item'; point: Id }
  | { type: 'set_quantity'; point: Id; quantity: number }
  | { type: 'set_side_by_side'; point: Id; on: boolean }
  | { type: 'set_per_box'; point: Id; per_box: number }
  | { type: 'set_socket_option'; point: Id; option: SocketOption; on: boolean }
  | { type: 'set_cable'; circuit: Id; cable: string }
  | { type: 'set_laying'; circuit: Id; laying: string }
  | { type: 'set_in_conduit'; circuit: Id; on: boolean }
  | { type: 'set_switch_kind'; point: Id; kind: string }
  /** Boutons-poussoirs du télérupteur de la dérivation, de 1 à 10 ; refusé sans télérupteur. */
  | { type: 'set_buttons'; branch: Id; buttons: number }
  | { type: 'set_split'; point: Id; split: number }
  /** Les trois valeurs d'un transformateur (tension d'entrée et de sortie en volts, puissance en watts) ; refusé sur tout autre élément. */
  | { type: 'set_transformer'; point: Id; volts_in: number; volts_out: number; power_w: number }
  /** La note libre d'un élément : espaces des bouts retirés ; refusée au-delà de 40 caractères, avec un retour à la ligne ou un caractère de contrôle. Vide : l'efface. */
  | { type: 'set_note'; point: Id; note: string }
  /** Un télérupteur posé arrive avec 2 boutons-poussoirs, qui partent avec lui. */
  | { type: 'set_device'; branch: Id; device: string | null }
  | { type: 'set_curve'; circuit: Id; curve: Curve }
  | { type: 'set_breaking_capacity'; circuit: Id; breaking_ka_x10: number }
  | { type: 'set_rcbo'; circuit: Id; rcd: Rcd | null }
  | { type: 'set_conductors'; circuit: Id; conductors: number | null }
  | { type: 'set_protective_conductor'; circuit: Id; on: boolean }
  | { type: 'set_fire_class'; circuit: Id; fire_class: string | null }
  | { type: 'set_length'; circuit: Id; length_m: number | null }
  | { type: 'set_segment'; branch: Id; segment: Segment | null }
  | { type: 'set_intermediates'; point: Id; intermediates: number }
  | { type: 'set_surge'; on: boolean }
  | { type: 'set_supply'; supply: Supply }
  | { type: 'add_board'; circuit: Id; name: string }
  | { type: 'rename_board'; board: Id; name: string }
  | { type: 'remove_board'; board: Id }
  | { type: 'set_meta'; field: string; value: string }
  | { type: 'clear_client_address' }
  | { type: 'set_paper'; a3: boolean }
  | { type: 'set_milliamps'; on: boolean }
  | { type: 'add_wall'; floor: Id; x1: number; y1: number; x2: number; y2: number; kind: WallKind }
  | { type: 'set_wall_kind'; wall: Id; kind: WallKind }
  | { type: 'set_wall_length'; wall: Id; length_cm: number }
  | { type: 'move_corner'; floor: Id; x: number; y: number; to_x: number; to_y: number }
  | { type: 'remove_wall'; wall: Id }
  | { type: 'add_room'; floor: Id; name: string; x: number; y: number }
  | { type: 'rename_room'; room: Id; name: string }
  | { type: 'move_room'; room: Id; x: number; y: number }
  | { type: 'remove_room'; room: Id }
  | { type: 'place'; floor: Id; what: Placed; x: number; y: number; angle: number }
  | { type: 'add_point_on_plan'; circuit: Id; kind: string; floor: Id; x: number; y: number; angle: number }
  | { type: 'move_placement'; placement: Id; x: number; y: number; angle: number }
  | { type: 'remove_placement'; placement: Id }
  | { type: 'add_opening'; wall: Id; kind: OpeningKind; at: number }
  | { type: 'move_opening'; opening: Id; wall: Id; at: number }
  | { type: 'set_opening_width'; opening: Id; width_cm: number }
  | { type: 'flip_opening'; opening: Id; side: boolean }
  | { type: 'remove_opening'; opening: Id }
  | { type: 'add_stair'; floor: Id; x: number; y: number }
  | { type: 'add_floor'; name: string; after?: Id | null; walls_from?: Id | null }
  | { type: 'rename_floor'; floor: Id; name: string }
  | { type: 'move_floor'; floor: Id; up: boolean }
  | { type: 'remove_floor'; floor: Id }
  | { type: 'move_stair'; stair: Id; x: number; y: number }
  | { type: 'set_stair'; stair: Id; width_cm: number; length_cm: number; angle: number; length2_cm: number; mirror: boolean }
  | { type: 'set_stair_shape'; stair: Id; shape: StairShape }
  | { type: 'remove_stair'; stair: Id }
  | { type: 'add_furniture'; floor: Id; kind: string; x: number; y: number }
  | { type: 'move_furniture'; furniture: Id; x: number; y: number; angle: number }
  | { type: 'set_furniture_size'; furniture: Id; width_cm: number; depth_cm: number }
  | { type: 'remove_furniture'; furniture: Id }
  | { type: 'move_image'; image: Id; x: number; y: number; angle: number }
  | { type: 'set_image'; image: Id; width_cm: number; mirror: boolean }
  | { type: 'remove_image'; image: Id }
  | { type: 'add_zone'; floor: Id; x: number; y: number }
  | { type: 'move_zone'; zone: Id; x: number; y: number; angle: number }
  | { type: 'set_zone'; zone: Id; width_cm: number; depth_cm: number; color: string }
  | { type: 'remove_zone'; zone: Id }
  | { type: 'rename_differential'; differential: Id; name: string }
  | { type: 'set_conduit'; circuit: Id; conduit: string | null }
  | { type: 'place_background'; floor: Id; x: number; y: number; scale: number; angle: number }
  | { type: 'scale_background'; floor: Id; x1: number; y1: number; x2: number; y2: number; length_cm: number }
  | { type: 'remove_background'; floor: Id };

export type Request =
  | { op: 'get' }
  | { op: 'apply'; command: Command }
  | { op: 'undo' }
  | { op: 'redo' }
  /** `pictures` : les images des fonds, par clé, gardées à part par le navigateur. */
  /** `document` : tel que gardé, de n'importe quel format lisible (un format 15 est mis à jour comme un fichier). */
  | { op: 'load'; document: unknown; pictures?: Record<string, string> }
  /** Met une image (JPEG ou PNG en base64) sous le niveau, en une étape annulable. */
  | { op: 'background'; floor: Id; data: string }
  /** Pose une image JPEG (base64) sur le plan, centrée en (x, y), imprimée (format 20), en une étape annulable. */
  | { op: 'image'; floor: Id; data: string; x: number; y: number }
  /** Répond l'image gardée sous cette clé, en adresse `data:` dans `file`. */
  | { op: 'picture'; key: string }
  | { op: 'new'; date: string; template?: string | null; template_file?: string | null; profile?: Profile | null }
  | { op: 'duplicate'; file: string; mode: 'version' | 'client'; date: string }
  | { op: 'thumbnail' }
  | { op: 'templates'; personal?: StoredTemplate[] }
  | { op: 'save_template'; name: string }
  | { op: 'rename_template'; file: string; name: string }
  | { op: 'open'; file: string }
  | { op: 'import'; file: string }
  /** Un nouveau projet à partir d'un fichier Trikker (docs/adr/0030-import-trikker.md) ; ce qui a été approché est dans `report`. */
  | { op: 'open_trikker'; file: string; date: string }
  | { op: 'save' }
  | { op: 'saved' }
  | { op: 'texts'; texts: Record<string, string> }
  /** L'écran affiché : la vue ne porte le dossier (`sheets`, `pages`) et le plan (`plans`) que sur leur écran
   * (docs/adr/0015-vue-par-ecran.md). `floor` : le niveau du plan, le premier par défaut. N'est pas une étape. */
  | { op: 'show'; screen: 'home' | 'project' | 'installation' | 'board' | 'plan' | 'dossier'; floor?: number }
  | { op: 'pdf' }
  /** Le projet au format de Trikker (`.trik`) dans `file`, et ce qui a été approché dans `report` (docs/adr/0029-export-trikker.md). */
  | { op: 'trikker'; date: string; lang: string };

export interface CoreErrorInfo { code: string }
/** Une différence entre le projet et le fichier Trikker : une clé `trikker.<code>` et les repères concernés. */
export interface TrikkerNote { code: string; items: string[] }
export interface Reply { ok: boolean; error: CoreErrorInfo | null; view: View; /** Contenu `.unifil` en réponse à `save`, PDF à `pdf`, miniature à `thumbnail`. */ file?: string; templates?: TemplateInfo[]; /** Réponse à `trikker` et à `open_trikker` : ce que le fichier dit autrement. */ report?: TrikkerNote[] }
