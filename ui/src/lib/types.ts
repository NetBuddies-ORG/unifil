// Miroir TypeScript des structures du cœur (crates/core-model). Le cœur fait foi.

export type Id = number;
export type Network = 'mono230' | 'tri230' | 'tri400_n';

export interface Differential { id: Id; sensitivity_ma: number; kind: 'A' | 'B'; rating_a: number; parent: Id | null }
export interface Point { id: Id; kind: string; quantity: number; side_by_side: boolean; per_box: number; control: string | null; buttons: number; device: string | null }
export interface Circuit { id: Id; name: string; differential: Id; breaker_a: number; section_x10: number; three_phase: boolean; cable: string; laying: string; points: Point[] }
export interface Meta { address: string; client: string; responsible: string; quality: string; vat: string; organism: string; number: string; version: string; date: string; a3: boolean }
export interface Document { format: number; next_id: Id; meta: Meta; network: Network; surge: boolean; differentials: Differential[]; circuits: Circuit[] }

export interface Kind {
  key: string;
  category: string;
  official: string | null;
  socket: boolean;
  light: boolean;
  dedicated: boolean;
  water: boolean;
  fixed: boolean;
  charger: boolean;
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
export type TargetType = 'meter' | 'differential' | 'circuit' | 'point' | 'surge';
export interface Control { key: string; official: string | null; symbols: number }
export interface Device { key: string; official: string | null; light_only: boolean }
export interface Laying { key: string; official: string; below: boolean; conduit: boolean }
export interface Target { t: TargetType; id: Id }
export interface Scene {
  width: number;
  height: number;
  lines: { x1: number; y1: number; x2: number; y2: number; class: 'wire' | 'bus' | 'ghost' }[];
  contacts: { x: number; y: number }[];
  masks: { x: number; y: number; w: number; h: number }[];
  texts: { x: number; y: number; text: string; anchor: 'start' | 'middle' | 'end'; vertical: boolean; bold: boolean; page_ref?: { to: boolean; page: number; detail: string } }[];
  symbols: { x: number; y: number; scale: number; kind: string; inline: boolean; per_box: number; vertical: boolean }[];
  hits: { x: number; y: number; w: number; h: number; target: Target }[];
  plus: { x: number; y: number; r: number; target: Target }[];
  legend: string[];
  breaks: { x: number; page: number }[];
  page: number;
  pages: number;
}

// Une ligne de la liste des circuits imprimée dans le dossier.
export interface Row { letter: string; name: string; sensitivity_ma: number; differential_type: 'A' | 'B'; breaker_a: number; poles: number; cable: string; laying: string; content: [string, number][] }

export interface Entitlements { max_circuits: number | null; watermark: boolean }

// Feuilles du dossier composées par le cœur (dossier.rs) : l'aperçu et le PDF dessinent les mêmes.
export type SheetItem =
  | { t: 'rect'; x: number; y: number; w: number; h: number; stroke: string | null; fill: string | null; width: number }
  | { t: 'line'; x1: number; y1: number; x2: number; y2: number; color: string; width: number }
  | { t: 'text'; x: number; y: number; text: string; size: number; bold: boolean; anchor: 'start' | 'middle' | 'end'; color: string; rotate: number; alpha: number }
  | { t: 'symbol'; x: number; y: number; scale: number; key: string };
export interface Sheet { width: number; height: number; diagram?: { page: number; x: number; y: number; w: number; h: number }; items: SheetItem[] }

export interface View {
  document: Document;
  labels: { circuits: Record<string, string>; points: Record<string, string> };
  scene: Scene;
  pages: Scene[];
  rows: Row[];
  sheets: Sheet[];
  /** Dessins des symboles par nom : source unique de l'écran et du PDF. */
  symbols: Record<string, string>;
  catalog: Kind[];
  controls: Control[];
  devices: Device[];
  cables: string[];
  layings: Laying[];
  findings: Finding[];
  can_undo: boolean;
  can_redo: boolean;
  /** Le document diffère du dernier fichier ouvert ou enregistré. */
  dirty: boolean;
  entitlements: Entitlements;
}

export type Command =
  | { type: 'set_network'; network: Network }
  | { type: 'add_differential'; parent: Id | null }
  | { type: 'set_differential'; differential: Id; sensitivity_ma: number; kind: 'A' | 'B'; rating_a: number }
  | { type: 'remove_differential'; differential: Id }
  | { type: 'add_circuit'; differential: Id }
  | { type: 'rename_circuit'; circuit: Id; name: string }
  | { type: 'set_breaker'; circuit: Id; amps: number }
  | { type: 'set_section'; circuit: Id; section_x10: number }
  | { type: 'set_three_phase'; circuit: Id; on: boolean }
  | { type: 'remove_circuit'; circuit: Id }
  | { type: 'add_point'; circuit: Id; kind: string }
  | { type: 'set_quantity'; point: Id; quantity: number }
  | { type: 'set_side_by_side'; point: Id; on: boolean }
  | { type: 'set_per_box'; point: Id; per_box: number }
  | { type: 'set_cable'; circuit: Id; cable: string }
  | { type: 'set_laying'; circuit: Id; laying: string }
  | { type: 'set_control'; point: Id; control: string | null }
  | { type: 'set_buttons'; point: Id; buttons: number }
  | { type: 'set_device'; point: Id; device: string | null }
  | { type: 'set_surge'; on: boolean }
  | { type: 'set_meta'; field: string; value: string }
  | { type: 'set_paper'; a3: boolean }
  | { type: 'remove_point'; point: Id };

export type Request =
  | { op: 'get' }
  | { op: 'apply'; command: Command }
  | { op: 'undo' }
  | { op: 'redo' }
  | { op: 'load'; document: Document }
  | { op: 'new'; date: string }
  | { op: 'open'; file: string }
  | { op: 'import'; file: string }
  | { op: 'save' }
  | { op: 'saved' }
  | { op: 'texts'; texts: Record<string, string> }
  | { op: 'pdf' };

export interface CoreErrorInfo { code: string; max?: number }
export interface Reply { ok: boolean; error: CoreErrorInfo | null; view: View; /** Contenu `.unifil` en réponse à `save`, PDF en réponse à `pdf`. */ file?: string }
