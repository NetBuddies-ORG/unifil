// Aide liée aux constats RGIE et de cohérence : lien vers la page de l'article officiel dans le PDF du SPF Économie,
// clé du conseil de résolution, et commande de correction directe en un clic lorsqu'une action sans ambiguïté existe.
import type { ProjectStep } from './steps';
import type { Command, Document, Finding, Reference } from './types';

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
