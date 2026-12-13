export const STEPS = ['project', 'installation', 'plan', 'dossier'] as const;
export type ProjectStep = (typeof STEPS)[number];