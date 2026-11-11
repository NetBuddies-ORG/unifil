// Les dessins des symboles viennent du cœur (`crates/core-model/src/symbols.rs`) : une seule source pour
// l'écran et le PDF. Ce module les garde à portée des composants ; il ne dessine rien lui-même.

/** Dessins par nom, reçus avec la vue (`View.symbols`). Réactif : les composants se redessinent à l'arrivée. */
export const drawings = $state<{ map: Record<string, string> }>({ map: {} });

const get = (name: string) => drawings.map[name] ?? drawings.map.appliance ?? '';
const outlets = (perBox: number) => Math.max(1, Math.min(4, perBox));

/** Symbole droit, centré dans sa case (bibliothèque, légende). */
export const symbolSvg = (kind: string, perBox = 1) => get(kind === 'socket' && perBox > 1 ? `socket/${outlets(perBox)}` : kind);

/** Symbole sur l'unifilaire : une prise suit le fil. */
export const sceneSymbolSvg = (kind: string, inline: boolean, perBox: number) => (inline ? get(`inline:socket/${outlets(perBox)}`) : symbolSvg(kind, perBox));

/** Icône d'un mode de pose : les marques sur un trait horizontal. */
export const layingIcon = (key: string) => drawings.map['icon:' + key] ?? '';
