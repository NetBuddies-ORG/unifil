import type {
  FurnitureView,
  Info,
  Item,
  ItemView,
  Note,
  OpeningView,
  Personal,
  Profile,
  Reply as CoreReply,
  Request as CoreRequest,
  StairView,
  Stored,
  Slot,
} from './core.gen';

export * from './core.gen';

export type Id = number;
export type Stroke = [number, number][];
export type SocketOption = 'earth' | 'child_safe' | 'waterproof' | 'switched' | 'controlled';
export type TargetType = 'meter' | 'earth' | 'board' | 'differential' | 'circuit' | 'branch' | 'point' | 'surge' | 'device';

type OptionalProperties<T, K extends PropertyKey> = T extends object
  ? Omit<T, Extract<K, keyof T>> & Partial<Pick<T, Extract<K, keyof T>>>
  : T;

/** Champs omis par le shell quand il n'a pas d'images ou de modèles personnels. */
export type Request = OptionalProperties<CoreRequest, 'pictures' | 'personal'>;
export type CoreErrorInfo = { code: string };
export type Reply = Omit<CoreReply, 'error'> & { error: CoreErrorInfo | null };
export type BoardSlot = Slot;
export type PlanItem = ItemView;
export type PlanOpening = OpeningView;
export type PlanStair = StairView;
export type PlanFurniture = FurnitureView;
export type SheetItem = Item;
export type TemplateInfo = Info;
export type PersonalTemplate = Personal;
export type StoredTemplate = Stored;
export type TrikkerNote = Note;

/** « Mes informations » : ce que le responsable des travaux écrit dans chaque cartouche. */
export const emptyProfile = (): Profile => ({
  responsible: '',
  quality: '',
  vat: '',
  street: '',
  house: '',
  postcode: '',
  city: '',
  country: '',
});

export const MAX_DIFFERENTIAL_NAME = 40;
export const MAX_NOTE_CHARS = 40;/** Jusqu'où un repère se déplace depuis son symbole, en cm sur chaque axe (`plan::LABEL_REACH_CM`). */
export const LABEL_REACH_CM = 300;
