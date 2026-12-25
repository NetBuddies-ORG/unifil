// Aide liée aux constats RGIE et de cohérence : lien vers la page de l'article officiel dans le PDF du SPF Économie,
// clé du conseil de résolution, et commande de correction directe en un clic lorsqu'une action sans ambiguïté existe.
import type { ProjectStep } from './steps';
import type { Command, Document, Finding, Reference, Target, View } from './types';

export interface ArticleLink {
  page: number;
  url: string;
}

export interface QuickFix {
  labelKey: string;
  params: Record<string, string | number>;
  command: Command;
}

/** Un champ du cartouche à remplir ; `missing_protective_conductor` commence pareil mais concerne un circuit. */
const ofTitleBlock = (finding: Finding): boolean => finding.code.startsWith('missing_') && finding.circuit === null;

/** L'étape où le constat se corrige : celle qu'ouvre un clic sur lui, et celle qui en porte le compte. */
export function stepOf(finding: Finding): ProjectStep {
  if (ofTitleBlock(finding)) return 'project';
  if (finding.code === 'points_to_place' || finding.code === 'bathroom_board_in_volume') return 'plan';
  return 'installation';
}

export interface FindingCount { toFix: number; toCheck: number }

/** « À corriger » ne compte que ce qui bloque le contrôle ; ce qui est seulement à vérifier se compte à part. */
export function countFindings(findings: Finding[]): FindingCount {
  const toFix = findings.filter((f) => f.severity !== 'warning').length;
  return { toFix, toCheck: findings.length - toFix };
}

export interface KeyedFinding { key: string; finding: Finding }

/** Ce qui bloque d'abord, puis ce qui est à vérifier, dans l'ordre du cœur. La clé suit un constat d'un calcul à l'autre :
 * le même revient avec la même clé après « Annuler ». */
export function sortFindings(findings: Finding[]): KeyedFinding[] {
  const seen = new Map<string, number>();
  const keyed = findings.map((finding) => {
    const id = `${finding.code}/${finding.circuit ?? ''}/${finding.differential ?? ''}`, n = seen.get(id) ?? 0;
    seen.set(id, n + 1);
    return { key: `${id}/${n}`, finding };
  });
  return [...keyed.filter((x) => x.finding.severity !== 'warning'), ...keyed.filter((x) => x.finding.severity === 'warning')];
}

/** Ce que le constat vise sur le schéma, ou `null` s'il porte sur toute l'installation ou sur une autre étape. */
export function targetOf(finding: Finding): Target | null {
  if (finding.circuit !== null) return { t: 'circuit', id: finding.circuit };
  if (finding.differential !== null) return { t: 'differential', id: finding.differential };
  if (finding.code.startsWith('earth_') || finding.code.startsWith('common_earth_')) return { t: 'earth', id: 0 };
  if (finding.code === 'supply_fire_class_fca') return { t: 'meter', id: 0 };
  return null;
}

/** La case de la liste des circuits que le constat met en cause. */
export function fieldOf(finding: Finding): 'breaker' | 'section' | 'laying' | null {
  switch (finding.code) {
    case 'breaker_too_high':
    case 'breaker_above_feed':
    case 'mixed_breaker_advice': return 'breaker';
    case 'socket_section_too_small': return 'section';
    case 'wires_need_conduit': return 'laying';
    default: return null;
  }
}

/** La phrase du constat, sans « Circuit B : » quand la lettre est déjà affichée à côté. */
export function findingText(finding: Finding, letter: string, t: (key: string, params?: Record<string, string | number>) => string): string {
  const ohms = finding.code.startsWith('earth_above_') || finding.code === 'common_earth_above_30_ohm';
  const text = t('finding.' + finding.code, { letter, value: ohms ? String(finding.value / 10).replace('.', ',') : finding.value, limit: finding.limit });
  const head = letter ? /^\S+ (\S+) ?: /.exec(text) : null;
  if (!head || head[1] !== letter) return text;
  const rest = text.slice(head[0].length);
  return rest.charAt(0).toUpperCase() + rest.slice(1);
}

/** Ce qu'une correction change, pour l'ampérage et la section : l'ancienne valeur et la nouvelle. */
export function fixChange(command: Command, doc: Document, section: (x10: number) => string): { from: string; to: string } | null {
  if (command.type !== 'set_breaker' && command.type !== 'set_section') return null;
  const circuit = doc.circuits.find((c) => c.id === command.circuit);
  if (!circuit) return null;
  return command.type === 'set_breaker' ? { from: `${circuit.breaker_a} A`, to: `${command.amps} A` } : { from: section(circuit.section_x10), to: section(command.section_x10) };
}

/** Les corrections groupées préparées par le cœur (`View.rating_fixes`), valeur par valeur : ce que le bouton annonce. */
export function groupChanges(fixes: View['rating_fixes'], doc: Document, section: (x10: number) => string): { circuit: number; from: string; to: string }[] {
  return fixes.flatMap((fix) => [
    { type: 'set_breaker', circuit: fix.circuit, amps: fix.breaker_a } as const,
    { type: 'set_section', circuit: fix.circuit, section_x10: fix.section_x10 } as const,
  ].flatMap((command) => {
    const change = fixChange(command, doc, section);
    return change && change.from !== change.to ? [{ circuit: fix.circuit, ...change }] : [];
  }));
}

/** Page imprimée et URL officielle (`#page=…`) de l'article cité par le constat, ou `null` hors RGIE. */
export function articleOf(finding: Finding, ref: Reference): ArticleLink | null {
  if (!finding.reference) return null;
  const code = ofTitleBlock(finding) ? 'title_block' : finding.code;
  const rule = ref.rules.find((r) => r.code === code) ?? ref.rules.find((r) => r.reference === finding.reference);
  if (!rule || !rule.page) return null;
  return {
    page: rule.page,
    url: `${ref.url}#page=${rule.page + ref.pdf_page_offset}`,
  };
}

/** Constats qui sont un conseil de prudence d'Unifil, sans article du RGIE (le cœur les rend sans référence). */
const ADVICE = new Set(['mixed_breaker_advice', 'pv_reinjection_rating']);

/** Mention affichée sous un constat sans article : conseil d'Unifil ou cohérence du schéma. */
export function noArticleKey(finding: Finding): string {
  return ADVICE.has(finding.code) ? 'findings.advice' : 'findings.consistency';
}

/** Clé i18n du conseil expliquant comment résoudre le constat. */
export function solutionKey(finding: Finding): string {
  if (finding.code === 'missing_vat') return 'finding.missing_vat.fix';
  if (ofTitleBlock(finding)) return 'finding.missing_meta.fix';
  return `finding.${finding.code}.fix`;
}

/** Correction directe annulable (commande du cœur) lorsqu'un réglage unique corrige le constat sans choix métier. */
export function quickFix(finding: Finding, doc: Document): QuickFix | null {
  const circuit = finding.circuit !== null ? doc.circuits.find((c) => c.id === finding.circuit) : undefined;
  const isFeed = circuit ? doc.boards.some((b) => b.feed === circuit.id) : false;

  switch (finding.code) {
    case 'breaker_too_high':
    case 'breaker_above_feed':
    case 'mixed_breaker_advice':
      if (!circuit || finding.limit <= 0) return null;
      return {
        labelKey: 'fix.setBreaker',
        params: { limit: finding.limit },
        command: { type: 'set_breaker', circuit: circuit.id, amps: finding.limit },
      };

    case 'socket_section_too_small':
      if (!circuit || circuit.section_x10 >= 25) return null;
      if (circuit.branches.some((b) => b.segment && b.segment.section_x10 < 25)) return null;
      return {
        labelKey: 'fix.setSection25',
        params: {},
        command: { type: 'set_section', circuit: circuit.id, section_x10: 25 },
      };

    case 'needs_30ma': {
      if (!circuit || isFeed) return null;
      const diff = doc.differentials.find((d) => d.id === circuit.differential);
      const boardId = diff ? diff.board : circuit.differential;
      const target = doc.differentials.find(
        (d) =>
          d.board === boardId &&
          d.sensitivity_ma <= 30 &&
          d.id !== circuit.differential &&
          doc.circuits.filter((x) => x.differential === d.id).length < 8,
      );
      if (target) {
        const at = doc.circuits.filter((x) => x.differential === target.id).length;
        return {
          labelKey: 'fix.moveTo30ma',
          params: {},
          command: { type: 'move_circuit', circuit: circuit.id, holder: target.id, at },
        };
      }
      return {
        labelKey: 'fix.setRcbo30ma',
        params: {},
        command: { type: 'set_rcbo', circuit: circuit.id, rcd: { sensitivity_ma: 30, kind: 'A' } },
      };
    }

    case 'head_rating_too_low': {
      const d = finding.differential !== null ? doc.differentials.find((x) => x.id === finding.differential) : undefined;
      if (!d || finding.limit <= d.rating_a) return null;
      return {
        labelKey: 'fix.setDiffRating',
        params: { limit: finding.limit },
        command: {
          type: 'set_differential',
          differential: d.id,
          sensitivity_ma: d.sensitivity_ma,
          kind: d.kind,
          rating_a: finding.limit,
        },
      };
    }

    case 'missing_protective_conductor':
      if (!circuit) return null;
      return {
        labelKey: 'fix.addEarth',
        params: {},
        command: { type: 'set_protective_conductor', circuit: circuit.id, on: true },
      };

    case 'charger_own_differential':
      if (!circuit || isFeed) return null;
      return {
        labelKey: 'fix.setOwn30ma',
        params: {},
        command: { type: 'set_rcbo', circuit: circuit.id, rcd: { sensitivity_ma: 30, kind: 'A' } },
      };

    case 'wires_need_conduit':
      if (!circuit || circuit.laying === 'overhead') return null;
      return {
        labelKey: 'fix.putInConduit',
        params: {},
        command: { type: 'set_in_conduit', circuit: circuit.id, on: true },
      };

    case 'conductors_inconsistent':
      if (!circuit || finding.limit <= 0) return null;
      return {
        labelKey: 'fix.setConductors',
        params: { limit: finding.limit },
        command: { type: 'set_conductors', circuit: circuit.id, conductors: null },
      };

    default:
      return null;
  }
}
