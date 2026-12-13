// Les dessins des symboles viennent du cœur (`crates/core-model/src/symbols.rs`) : une seule source pour
// l'écran et le PDF. Ce module les garde à portée des composants ; il ne dessine rien lui-même.

/** Dessins par nom, reçus avec la vue (`View.symbols`). Réactif : les composants se redessinent à l'arrivée. */
export const drawings = $state<{ map: Record<string, string> }>({ map: {} });

const get = (name: string) => drawings.map[name] ?? drawings.map.appliance ?? '';
const outlets = (perBox: number) => Math.max(1, Math.min(4, perBox));

// Nom d'un dessin, comme le cœur le calcule (`symbols::name`) : une prise porte son nombre de prises et,
// si ses options ne sont pas celles d'une prise neuve (« ec » : terre et sécurité enfant), leurs lettres.
const DEFAULT_SOCKET = 'ec';
// Un luminaire étanche (format 20) : son dessin porte un « h » (`symbols::WATERPROOF`).
const WATERPROOF = 'w';
function name(kind: string, inline: boolean, perBox: number, opts: string): string {
  if (kind !== 'socket') return opts === WATERPROOF ? `${kind}:${WATERPROOF}` : kind;
  const n = outlets(perBox), variant = opts === DEFAULT_SOCKET ? '' : ':' + opts;
  if (inline) return `inline:socket/${n}${variant}`;
  return n === 1 && !variant ? 'socket' : `socket/${n}${variant}`;
}

/** Symbole droit, centré dans sa case (bibliothèque, légende). */
export const symbolSvg = (kind: string, perBox = 1, opts = DEFAULT_SOCKET) => get(name(kind, false, perBox, opts));

/** Symbole sur l'unifilaire : une prise suit le fil ; `opts` vient de la scène (options de la prise). */
export const sceneSymbolSvg = (kind: string, inline: boolean, perBox: number, opts: string) => get(name(kind, inline, perBox, inline || opts === WATERPROOF ? opts : DEFAULT_SOCKET));

/** Icône d'un mode de pose : les marques sur un trait horizontal. */
export const layingIcon = (key: string) => drawings.map['icon:' + key] ?? '';
